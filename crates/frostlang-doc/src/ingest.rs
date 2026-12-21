//! Reading Markdown into the IR, total-or-error: every construct maps to the IR, or reading fails at it.

use std::collections::HashSet;
use std::ops::Range;

use frostlang::docs::MarkdownOrigin;
use frostlang::{MarkdownSource, is_identifier_like_and_not_keyword};
use pulldown_cmark::{
    BrokenLink, CodeBlockKind, CowStr, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd,
};

use crate::ir::{name_from_text, section_name, split_section};
use crate::{Alignment, Block, Disambiguator, Document, IngestError, Inline, ItemKind, LinkTarget};
use crate::{expect, signature};

/// The scheme of a link to something documented in Frost's documentation.
pub(crate) const FROST_SCHEME: &str = "frost:";

/// The fence info string of an example that is run and checked.
pub(crate) const TESTED: &str = "frost";

/// The fence info string of an example that is not run.
pub(crate) const ILLUSTRATIVE: &str = "frost illustrative";

/// The fence info string of an entry's signature.
pub(crate) const SIGNATURE: &str = "frost signature";

/// The heading class marking a type.
pub(crate) const TYPE_CLASS: &str = "type";

/// The heading class marking an entry that documents a namespace.
pub(crate) const NAMESPACE_CLASS: &str = "namespace";

/// What a heading's attribute block marks it as, if it has one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HeadingMark {
    /// `{.type}`: a type.
    Type,
    /// `{.namespace}`: an entry documenting a namespace.
    Namespace,
}

impl HeadingMark {
    /// The mark a heading's classes give it, if they are exactly one known class.
    fn of(classes: &[CowStr]) -> Option<Self> {
        match classes {
            [class] if &**class == TYPE_CLASS => Some(Self::Type),
            [class] if &**class == NAMESPACE_CLASS => Some(Self::Namespace),
            _ => None,
        }
    }

    /// The attribute block's text, between its braces.
    fn attribute(self) -> String {
        let class = match self {
            Self::Type => TYPE_CLASS,
            Self::Namespace => NAMESPACE_CLASS,
        };
        format!(".{class}")
    }
}

impl Document {
    /// Reads a document of a module's documentation (its own, or a namespace's) from the Markdown of `docs`.
    pub fn read_module(docs: &MarkdownSource) -> Result<Self, IngestError> {
        Self::read(docs, Context::Module)
    }

    /// Reads a page, about the language or a host's own, from the Markdown of `docs`,
    /// as [`read_module`](Self::read_module) reads a module's document, except that a page documents no entries or types.
    pub fn read_page(docs: &MarkdownSource) -> Result<Self, IngestError> {
        Self::read(docs, Context::Page)
    }

    fn read(docs: &MarkdownSource, context: Context) -> Result<Self, IngestError> {
        let (title, summary, body) = read_document(docs, context)?;
        Ok(Self {
            name: docs.name().to_string(),
            title,
            summary,
            body,
        })
    }
}

/// What a run of blocks belongs to, which decides what it may hold.
#[derive(Clone, Debug)]
enum Context {
    /// A module, or a section of one: entries and types are allowed.
    Module,
    /// A page, or a section of one: neither entries nor types are allowed.
    Page,
    /// An entry's body: neither entries nor types are allowed.
    Entry,
    /// A type's body: entries for its members are allowed, each path beginning with the type's name.
    Type(String),
}

/// A document's title, summary, and body.
type DocumentParts = (String, Vec<Inline>, Vec<Block>);

fn read_document(docs: &MarkdownSource, context: Context) -> Result<DocumentParts, IngestError> {
    let Some(markdown) = docs.markdown() else {
        return Err(IngestError::NotIncluded {
            origin: docs.origin().clone(),
        });
    };
    Reader::new(markdown, docs.origin())?.document(context)
}

/// Resolves a shortcut link whose label is a code span, as in ``[`random.seed`]``, as a Frost link to that path.
/// Any other unresolved reference is left as the text it is.
fn frost_shortcut<'a>(link: BrokenLink<'a>) -> Option<(CowStr<'a>, CowStr<'a>)> {
    if link.link_type != LinkType::Shortcut {
        return None;
    }
    let path = link.reference.strip_prefix('`')?.strip_suffix('`')?;
    if path.is_empty() || path.contains('`') {
        return None;
    }
    Some((format!("{FROST_SCHEME}{path}").into(), "".into()))
}

struct Reader<'a> {
    events: Vec<(Event<'a>, Range<usize>)>,
    next: usize,
    markdown: &'a str,
    origin: &'a MarkdownOrigin,
    /// The paths of the entries read so far, each documented once.
    entry_paths: HashSet<String>,
    /// The names of the types read so far, each documented once.
    type_names: HashSet<String>,
    /// The names of the sections read so far, each unique in the document.
    section_names: HashSet<String>,
}

type IngestResult<T> = Result<T, IngestError>;

impl<'a> Reader<'a> {
    fn new(markdown: &'a str, origin: &'a MarkdownOrigin) -> IngestResult<Self> {
        // Footnotes are parsed only to be rejected: unparsed, their syntax would read as links.
        let options =
            Options::ENABLE_TABLES | Options::ENABLE_HEADING_ATTRIBUTES | Options::ENABLE_FOOTNOTES;
        let parser = Parser::new_with_broken_link_callback(markdown, options, Some(frost_shortcut));
        let mut reader = Self {
            events: Vec::new(),
            next: 0,
            markdown,
            origin,
            entry_paths: HashSet::new(),
            type_names: HashSet::new(),
            section_names: HashSet::new(),
        };
        // A link reference definition reads as no event at all, so it is rejected up front.
        if let Some(offset) = parser
            .reference_definitions()
            .iter()
            .map(|(_, definition)| definition.span.start)
            .min()
        {
            return Err(reader.error(
                offset,
                "a link is written inline, as `[text](url)`, not through a reference definition",
            ));
        }
        reader.events = parser.into_offset_iter().collect();
        Ok(reader)
    }

    fn peek(&self) -> Option<&Event<'a>> {
        self.events.get(self.next).map(|(event, _)| event)
    }

    /// The source of the event last taken.
    fn last_source(&self) -> &'a str {
        let (_, range) = &self.events[self.next - 1];
        &self.markdown[range.clone()]
    }

    /// Errors unless the heading last taken ends in exactly the attribute block `expected`, or in none for `None`.
    /// The parser drops what it ignores in a block (a block such as `{}`, or any token one character long) without reporting it,
    /// so the block is checked in the source.
    fn check_attributes(
        &self,
        offset: usize,
        expected: Option<&str>,
        message: &str,
    ) -> IngestResult<()> {
        let block = attribute_block(heading_text_source(self.last_source())).map(str::trim);
        if block == expected {
            Ok(())
        } else {
            Err(self.error(offset, message))
        }
    }

    /// The next event and where it begins, or an error at the end of the Markdown.
    fn take(&mut self) -> IngestResult<(Event<'a>, usize)> {
        match self.events.get(self.next) {
            Some((event, range)) => {
                self.next += 1;
                Ok((event.clone(), range.start))
            }
            None => Err(self.error(self.markdown.len(), "the Markdown ends unexpectedly")),
        }
    }

    /// Where the next event begins, or the end of the Markdown.
    fn offset(&self) -> usize {
        self.events
            .get(self.next)
            .map_or(self.markdown.len(), |(_, range)| range.start)
    }

    fn error(&self, offset: usize, message: impl Into<String>) -> IngestError {
        let before = &self.markdown[..offset];
        let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
        IngestError::Invalid {
            origin: self.origin.clone(),
            line: to_u32(before.matches('\n').count() + 1),
            column: to_u32(before[line_start..].chars().count() + 1),
            message: message.into(),
        }
    }

    fn document(mut self, context: Context) -> IngestResult<DocumentParts> {
        const TITLE_FIRST: &str = "a document begins with its title, a `#` heading";
        let offset = self.offset();
        let Ok((
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1,
                id,
                classes,
                attrs,
            }),
            _,
        )) = self.take()
        else {
            return Err(self.error(offset, TITLE_FIRST));
        };
        const NO_ATTRIBUTES: &str = "a title has no attributes";
        if id.is_some() || !classes.is_empty() || !attrs.is_empty() {
            return Err(self.error(offset, NO_ATTRIBUTES));
        }
        self.check_attributes(offset, None, NO_ATTRIBUTES)?;
        let title = self.plain_heading_text(offset)?;
        let summary = self.summary(offset, "the title")?;
        let body = self.blocks(1, &context)?;
        if self.next < self.events.len() {
            return Err(self.error(self.offset(), "a document has only one `#` heading"));
        }
        Ok((title, summary, body))
    }

    /// The text of a heading allowing no formatting, through its end.
    fn plain_heading_text(&mut self, offset: usize) -> IngestResult<String> {
        let text = self.inlines(TagEnd::Heading(HeadingLevel::H1))?;
        match text.as_slice() {
            [Inline::Text { text }] => Ok(text.clone()),
            [] => Err(self.error(offset, "a title is not empty")),
            _ => Err(self.error(offset, "a title is plain text, without formatting")),
        }
    }

    /// The paragraph that must follow a heading at `offset`, which `what` names.
    fn summary(&mut self, offset: usize, what: &str) -> IngestResult<Vec<Inline>> {
        if self.peek() != Some(&Event::Start(Tag::Paragraph)) {
            return Err(self.error(offset, format!("a summary paragraph must follow {what}")));
        }
        self.take()?;
        self.inlines(TagEnd::Paragraph)
    }

    /// Blocks under a heading of `level`, through the next heading of `level` or a smaller number:
    /// a sibling, or one enclosing it.
    fn blocks(&mut self, level: usize, context: &Context) -> IngestResult<Vec<Block>> {
        let mut blocks = Vec::new();
        while let Some(event) = self.peek() {
            if let Event::Start(Tag::Heading {
                level: next_level, ..
            }) = event
            {
                let next_level = *next_level as usize;
                if next_level <= level {
                    break;
                }
                if next_level > level + 1 {
                    return Err(self.error(
                        self.offset(),
                        format!(
                            "a level-{next_level} heading must be under a level-{} one",
                            next_level - 1
                        ),
                    ));
                }
                blocks.push(self.heading(next_level, context)?);
            } else {
                blocks.push(self.block()?);
            }
        }
        Ok(blocks)
    }

    /// The heading next, at `level`, and the blocks under it.
    fn heading(&mut self, level: usize, context: &Context) -> IngestResult<Block> {
        let (event, offset) = self.take()?;
        let Event::Start(Tag::Heading {
            level: heading_level,
            id,
            classes,
            attrs,
        }) = event
        else {
            unreachable!("`blocks` sees a heading start before calling `heading`");
        };
        const ONE_MARK: &str = "a heading's only attribute is `{.type}`, marking a type, or `{.namespace}`, marking an entry that documents a namespace";
        let mark = HeadingMark::of(&classes);
        if id.is_some() || !attrs.is_empty() || (mark.is_none() && !classes.is_empty()) {
            return Err(self.error(offset, ONE_MARK));
        }
        let expected = mark.map(HeadingMark::attribute);
        self.check_attributes(offset, expected.as_deref(), ONE_MARK)?;
        let title = self.inlines(TagEnd::Heading(heading_level))?;
        match (title.as_slice(), mark) {
            ([Inline::Code { code: name }], Some(HeadingMark::Type)) => {
                self.type_block(offset, level, name, context)
            }
            ([Inline::Code { code: path }], None | Some(HeadingMark::Namespace)) => {
                let marked_namespace = mark == Some(HeadingMark::Namespace);
                self.entry(offset, level, path, marked_namespace, context)
            }
            (_, Some(HeadingMark::Type)) => {
                Err(self.error(offset, "a type's heading is its name, as a code span"))
            }
            (_, Some(HeadingMark::Namespace)) => Err(self.error(
                offset,
                "`{.namespace}` marks an entry, whose heading is its path, as a code span",
            )),
            ([], None) => Err(self.error(offset, "a heading is not empty")),
            (_, None) => self.section(offset, level, title, context),
        }
    }

    /// The section titled `title`, whose heading at `level` begins at `offset`, and the blocks under it.
    fn section(
        &mut self,
        offset: usize,
        level: usize,
        title: Vec<Inline>,
        context: &Context,
    ) -> IngestResult<Block> {
        let name = section_name(&title);
        if let Some(name) = &name
            && !self.section_names.insert(name.clone())
        {
            return Err(self.error(
                offset,
                format!(
                    "another section of the document is named `{name}`: a section's name, made from its heading's text, is unique in its document"
                ),
            ));
        }
        Ok(Block::Section {
            title,
            name,
            content: self.blocks(level, context)?,
        })
    }

    /// The entry at `path`, whose heading at `level` begins at `offset`, and the blocks under it.
    /// `marked_namespace` is whether its heading is marked `{.namespace}`.
    fn entry(
        &mut self,
        offset: usize,
        level: usize,
        path: &str,
        marked_namespace: bool,
        context: &Context,
    ) -> IngestResult<Block> {
        match context {
            Context::Module => {}
            Context::Type(name) => {
                let is_member = path
                    .strip_prefix(name.as_str())
                    .is_some_and(|rest| rest.starts_with('.'));
                if !is_member {
                    return Err(self.error(
                        offset,
                        format!("a member of the type `{name}` has a path beginning `{name}.`"),
                    ));
                }
            }
            Context::Entry => {
                return Err(self.error(
                    offset,
                    "an entry holds no other entry: name a nested item by its path, as in `a.b`",
                ));
            }
            Context::Page => return Err(self.error(offset, "a page documents no entries")),
        }
        if !path.split('.').all(is_identifier_like_and_not_keyword) {
            return Err(self.error(
                offset,
                format!("an entry's path is names separated by `.`, none of them a keyword, not `{path}`"),
            ));
        }
        if !self.entry_paths.insert(path.to_string()) {
            return Err(self.error(offset, format!("the entry `{path}` is documented twice")));
        }
        let summary = self.summary(offset, "an entry's heading")?;
        let item_kind = self.entry_kind(offset, marked_namespace, context)?;
        let mut body = Vec::new();
        if item_kind == ItemKind::Function {
            body.push(self.signature()?);
        }
        body.extend(self.blocks(level, &Context::Entry)?);
        Ok(Block::Entry {
            path: path.to_string(),
            item_kind,
            summary,
            body,
        })
    }

    /// The kind of item the entry whose heading begins at `offset` documents, its summary read:
    /// a Function if a signature is next, a namespace if `marked_namespace`, otherwise a constant.
    /// A type's member, read in `context`, is a Function.
    fn entry_kind(
        &self,
        offset: usize,
        marked_namespace: bool,
        context: &Context,
    ) -> IngestResult<ItemKind> {
        let item_kind = match (self.signature_next(), marked_namespace) {
            (true, true) => {
                return Err(self.error(
                    self.offset(),
                    "an entry marked `{.namespace}` documents a namespace, which has no signature",
                ));
            }
            (true, false) => ItemKind::Function,
            (false, true) => ItemKind::Namespace,
            (false, false) => ItemKind::Constant,
        };
        if let Context::Type(name) = context
            && item_kind != ItemKind::Function
        {
            return Err(self.error(
                offset,
                format!(
                    "a member of the type `{name}` is a method: a `{SIGNATURE}` fence follows its summary"
                ),
            ));
        }
        Ok(item_kind)
    }

    /// Whether the next event begins a signature fence.
    fn signature_next(&self) -> bool {
        matches!(
            self.peek(),
            Some(Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))) if info.trim() == SIGNATURE
        )
    }

    /// The signature fence next, which [`signature_next`](Self::signature_next) has found.
    fn signature(&mut self) -> IngestResult<Block> {
        let (_, offset) = self.take()?;
        let source = self.last_source();
        let code = self.fenced_code(offset)?;
        let (path, forms) = signature::read(&code).map_err(|error| {
            // The fence's lines of code follow its opening line, one for one.
            let line_offset = error
                .line
                .and_then(|line| source.match_indices('\n').nth(line))
                .map_or(offset, |(newline, _)| offset + newline + 1);
            self.error(line_offset, error.message)
        })?;
        Ok(Block::Signature { path, forms })
    }

    fn type_block(
        &mut self,
        offset: usize,
        level: usize,
        name: &str,
        context: &Context,
    ) -> IngestResult<Block> {
        match context {
            Context::Module => {}
            Context::Page => return Err(self.error(offset, "a page documents no types")),
            Context::Entry | Context::Type(_) => {
                return Err(self.error(
                    offset,
                    "a type belongs to a module, not to an entry or type",
                ));
            }
        }
        if !is_identifier_like_and_not_keyword(name) {
            return Err(self.error(
                offset,
                format!("a type's name is one name, not a path or a keyword: not `{name}`"),
            ));
        }
        if !self.type_names.insert(name.to_string()) {
            return Err(self.error(offset, format!("the type `{name}` is documented twice")));
        }
        let summary = self.summary(offset, "a type's heading")?;
        Ok(Block::Type {
            name: name.to_string(),
            summary,
            body: self.blocks(level, &Context::Type(name.to_string()))?,
        })
    }

    /// The block next, which is not a heading.
    fn block(&mut self) -> IngestResult<Block> {
        let (event, offset) = self.take()?;
        match event {
            Event::Start(Tag::Paragraph) => Ok(Block::Paragraph {
                text: self.inlines(TagEnd::Paragraph)?,
            }),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                let code = self.fenced_code(offset)?;
                self.fence(offset, &info, code)
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Indented)) => {
                Err(self.error(offset, "code is fenced with ``` rather than indented"))
            }
            Event::Start(Tag::List(start)) => self.list(offset, start),
            Event::Start(Tag::Table(alignments)) => self.table(&alignments),
            Event::Start(Tag::Heading { .. }) => {
                Err(self.error(offset, "a list item holds no heading"))
            }
            other => Err(self.unsupported(offset, &other)),
        }
    }

    /// The contents of the fenced code block just begun at `offset`, through its end.
    fn fenced_code(&mut self, offset: usize) -> IngestResult<String> {
        // An unclosed fence runs to the end of the document, swallowing what follows.
        if !is_closed_fence(self.last_source()) {
            return Err(self.error(offset, "a fence is closed by a matching fence line"));
        }
        self.code_text()
    }

    /// The contents of a code block, through its end.
    fn code_text(&mut self) -> IngestResult<String> {
        let mut code = String::new();
        loop {
            match self.take()? {
                (Event::Text(text), _) => code.push_str(&text),
                (Event::End(TagEnd::CodeBlock), _) => break,
                (other, offset) => return Err(self.unsupported(offset, &other)),
            }
        }
        if code.ends_with('\n') {
            code.pop();
        }
        Ok(code)
    }

    /// The fenced block whose info string is `info`, holding `code`, beginning at `offset`.
    fn fence(&self, offset: usize, info: &str, code: String) -> IngestResult<Block> {
        match info.trim() {
            TESTED => self.tested_example(offset, &code),
            ILLUSTRATIVE => {
                if code.lines().any(|line| line.starts_with(expect::PREFIX)) {
                    return Err(self.error(
                        offset,
                        format!(
                            "an illustrative example has no `{}` expectation",
                            expect::PREFIX
                        ),
                    ));
                }
                Ok(Block::Example { code, expect: None })
            }
            SIGNATURE => Err(self.error(
                offset,
                format!(
                    "a `{SIGNATURE}` fence is the first block after an entry's summary, and an entry has at most one"
                ),
            )),
            "" => Ok(Block::Code {
                language: None,
                code,
            }),
            language => {
                let is_language = language
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_+.-".contains(c));
                if !is_language || language.starts_with(TESTED) {
                    return Err(self.error(
                        offset,
                        format!(
                            "a fence names one language, or is `{TESTED}`, `{ILLUSTRATIVE}`, or `{SIGNATURE}`, not `{language}`"
                        ),
                    ));
                }
                Ok(Block::Code {
                    language: Some(language.to_string()),
                    code,
                })
            }
        }
    }

    /// A tested example from its fence's `text`: its code, then its expectation, which is evaluated.
    fn tested_example(&self, offset: usize, text: &str) -> IngestResult<Block> {
        let split = expect::split(text).map_err(|message| self.error(offset, message))?;
        let Some(expectation) = split.expectation else {
            return Err(self.error(
                offset,
                format!(
                    "a `{TESTED}` example ends with its `{}` expectation, or is marked `{ILLUSTRATIVE}`",
                    expect::PREFIX
                ),
            ));
        };
        if split.code.is_empty() {
            return Err(self.error(offset, "an example has code before its expectation"));
        }
        let expectation =
            expect::evaluate(&expectation).map_err(|message| self.error(offset, message))?;
        Ok(Block::Example {
            code: split.code,
            expect: Some(expectation),
        })
    }

    fn list(&mut self, offset: usize, start: Option<u64>) -> IngestResult<Block> {
        if start.is_some_and(|start| start != 1) {
            return Err(self.error(offset, "a numbered list starts at 1"));
        }
        let mut items = Vec::new();
        loop {
            match self.take()? {
                (Event::Start(Tag::Item), _) => items.push(self.item()?),
                (Event::End(TagEnd::List(_)), _) => break,
                (other, offset) => return Err(self.unsupported(offset, &other)),
            }
        }
        Ok(Block::List {
            ordered: start.is_some(),
            items,
        })
    }

    /// A list item's blocks, through its end.
    /// A tight list's item holds its text directly, rather than in a paragraph; it is read as one.
    fn item(&mut self) -> IngestResult<Vec<Block>> {
        let mut blocks = Vec::new();
        loop {
            match self.peek() {
                Some(Event::End(TagEnd::Item)) => {
                    self.take()?;
                    return Ok(blocks);
                }
                Some(event) if is_inline(event) => {
                    let mut text = Vec::new();
                    while self.peek().is_some_and(is_inline) {
                        self.inline(&mut text)?;
                    }
                    blocks.push(Block::Paragraph { text });
                }
                Some(_) => blocks.push(self.block()?),
                None => return Err(self.error(self.offset(), "the Markdown ends unexpectedly")),
            }
        }
    }

    fn table(&mut self, alignments: &[pulldown_cmark::Alignment]) -> IngestResult<Block> {
        let alignments = alignments
            .iter()
            .map(|alignment| match alignment {
                pulldown_cmark::Alignment::None => Alignment::None,
                pulldown_cmark::Alignment::Left => Alignment::Left,
                pulldown_cmark::Alignment::Center => Alignment::Center,
                pulldown_cmark::Alignment::Right => Alignment::Right,
            })
            .collect();
        let mut header = Vec::new();
        let mut rows = Vec::new();
        loop {
            match self.take()? {
                (Event::Start(Tag::TableHead), _) => header = self.cells(TagEnd::TableHead)?,
                (Event::Start(Tag::TableRow), _) => rows.push(self.cells(TagEnd::TableRow)?),
                (Event::End(TagEnd::Table), _) => break,
                (other, offset) => return Err(self.unsupported(offset, &other)),
            }
        }
        Ok(Block::Table {
            alignments,
            header,
            rows,
        })
    }

    /// The cells of the table row just begun, through `end`.
    fn cells(&mut self, end: TagEnd) -> IngestResult<Vec<Vec<Inline>>> {
        let row_end = self.events[self.next - 1].1.end;
        let mut cells = Vec::new();
        let mut cells_end = self.events[self.next - 1].1.start;
        loop {
            match self.take()? {
                (Event::Start(Tag::TableCell), _) => {
                    cells_end = self.events[self.next - 1].1.end;
                    cells.push(self.inlines(TagEnd::TableCell)?);
                }
                (Event::End(found), _) if found == end => break,
                (other, offset) => return Err(self.unsupported(offset, &other)),
            }
        }
        // The parser drops a row's cells beyond the header's count without reporting them.
        let rest = &self.markdown[cells_end..row_end];
        if let Some(dropped) = rest.find(|c: char| !c.is_whitespace() && c != '|') {
            return Err(self.error(
                cells_end + dropped,
                "a table row has no more cells than its header; a `|` in a cell is escaped as `\\|`",
            ));
        }
        Ok(cells)
    }

    /// Inline content, through `end`.
    fn inlines(&mut self, end: TagEnd) -> IngestResult<Vec<Inline>> {
        let mut text = Vec::new();
        loop {
            if self.peek() == Some(&Event::End(end)) {
                self.take()?;
                return Ok(text);
            }
            self.inline(&mut text)?;
        }
    }

    /// Reads the inline element next onto the end of `text`.
    fn inline(&mut self, text: &mut Vec<Inline>) -> IngestResult<()> {
        let (event, offset) = self.take()?;
        let inline = match event {
            Event::Text(plain) => {
                push_text(text, &plain);
                return Ok(());
            }
            Event::SoftBreak => {
                push_text(text, " ");
                return Ok(());
            }
            Event::Code(code) => Inline::Code {
                code: code.to_string(),
            },
            Event::Start(Tag::Emphasis) => Inline::Emphasis {
                text: self.inlines(TagEnd::Emphasis)?,
            },
            Event::Start(Tag::Strong) => Inline::Strong {
                text: self.inlines(TagEnd::Strong)?,
            },
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                ..
            }) => self.link(offset, link_type, &dest_url, &title)?,
            other => return Err(self.unsupported(offset, &other)),
        };
        text.push(inline);
        Ok(())
    }

    fn link(
        &mut self,
        offset: usize,
        link_type: LinkType,
        destination: &str,
        title: &str,
    ) -> IngestResult<Inline> {
        if link_type == LinkType::Email {
            return Err(self.error(offset, "an email address is linked as `[text](mailto:...)`"));
        }
        if !title.is_empty() {
            return Err(self.error(offset, "a link has no title"));
        }
        let Some(written) = destination.strip_prefix(FROST_SCHEME) else {
            return Ok(Inline::Link {
                target: LinkTarget::Url {
                    url: destination.to_string(),
                },
                text: self.inlines(TagEnd::Link)?,
            });
        };
        let (written_path, section) = split_section(written);
        let (disambiguator, path) = Disambiguator::split(written_path).map_err(|prefix| {
            let prefixes =
                Disambiguator::ALL.map(|disambiguator| format!("`{}`", disambiguator.prefix()));
            let message = format!(
                "`{prefix}@` is no disambiguator: a Frost link's path may begin with one of {}",
                prefixes.join(", ")
            );
            self.error(offset, message)
        })?;
        if let Some(section) = section {
            self.check_section_link(offset, link_type, disambiguator, path, section)?;
            return Ok(Inline::Link {
                target: LinkTarget::Section {
                    path: path.to_string(),
                    section: section.to_string(),
                },
                text: self.inlines(TagEnd::Link)?,
            });
        }
        if path.is_empty() {
            return Err(self.error(offset, "a `frost:` link names a path"));
        }
        let mut text = self.inlines(TagEnd::Link)?;
        // A shortcut shows the bare path: its disambiguator only chooses where the link goes.
        if link_type == LinkType::ShortcutUnknown
            && let [Inline::Code { code }] = text.as_mut_slice()
            && code == written
        {
            *code = path.to_string();
        }
        Ok(Inline::Link {
            target: LinkTarget::Frost {
                path: path.to_string(),
                disambiguator,
            },
            text,
        })
    }

    /// Errors unless a Frost link of `link_type` to `section`, of the document at `path` with `disambiguator`, is written as one may be:
    /// inline, naming the document by its path alone, and the section by a name a heading could have.
    fn check_section_link(
        &self,
        offset: usize,
        link_type: LinkType,
        disambiguator: Option<Disambiguator>,
        path: &str,
        section: &str,
    ) -> IngestResult<()> {
        if link_type == LinkType::ShortcutUnknown {
            return Err(self.error(
                offset,
                "a link to a section is written inline, as `[text](frost:lang.functions#rest-parameters)`, not as a shortcut",
            ));
        }
        if path.is_empty() {
            return Err(self.error(
                offset,
                "a link to a section names its document's path, as `frost:lang.functions#rest-parameters`",
            ));
        }
        if disambiguator.is_some() {
            return Err(self.error(
                offset,
                "a link to a section names its document by a path alone, without a disambiguator",
            ));
        }
        if section.is_empty() {
            return Err(self.error(offset, "a link's `#` is followed by a section's name"));
        }
        if name_from_text(section).as_deref() != Some(section) {
            return Err(self.error(
                offset,
                format!(
                    "`{section}` is no section's name: a name is made from its heading's text, lowercase ASCII letters and digits with each run of anything else one `-`, as `rest-parameters`"
                ),
            ));
        }
        Ok(())
    }

    /// The error for a construct the documentation format has no place for.
    fn unsupported(&self, offset: usize, event: &Event<'_>) -> IngestError {
        let construct = match event {
            Event::Html(_) | Event::InlineHtml(_) | Event::Start(Tag::HtmlBlock) => "raw HTML",
            Event::Start(Tag::Image { .. }) => "an image",
            Event::Start(Tag::BlockQuote(_)) => "a block quote",
            Event::Rule => "a horizontal rule",
            Event::HardBreak => "a hard line break",
            Event::FootnoteReference(_) | Event::Start(Tag::FootnoteDefinition(_)) => "a footnote",
            _ => "this construct",
        };
        self.error(
            offset,
            format!("documentation has no place for {construct}"),
        )
    }
}

/// Whether `event` begins inline content, which a tight list's item holds directly.
fn is_inline(event: &Event<'_>) -> bool {
    matches!(
        event,
        Event::Text(_)
            | Event::Code(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::InlineHtml(_)
            | Event::InlineMath(_)
            | Event::FootnoteReference(_)
            | Event::Start(
                Tag::Emphasis
                    | Tag::Strong
                    | Tag::Strikethrough
                    | Tag::Superscript
                    | Tag::Subscript
                    | Tag::Link { .. }
                    | Tag::Image { .. }
            )
    )
}

/// The content of the attribute block ending a heading's text, as `.type` for `{.type}`, if it has one.
fn attribute_block(heading_text: &str) -> Option<&str> {
    let inner = heading_text.strip_suffix('}')?;
    if inner.ends_with('\\') {
        return None;
    }
    let open = inner.rfind('{')?;
    if inner[..open].ends_with('\\') {
        return None;
    }
    Some(&inner[open + 1..])
}

/// The part of a heading's source holding its text and any attribute block,
/// without an ATX heading's closing `#`s or a setext heading's underline.
fn heading_text_source(source: &str) -> &str {
    let source = source.trim_end();
    if let Some((text, underline)) = source.rsplit_once('\n')
        && !underline.trim().is_empty()
        && underline.trim().chars().all(|c| c == '=' || c == '-')
    {
        return text.trim_end();
    }
    // A closing sequence is `#`s preceded by a space, or the whole heading after its opening `#`s.
    let without_closing = source.trim_end_matches('#');
    if without_closing.ends_with(char::is_whitespace) {
        without_closing.trim_end()
    } else {
        source
    }
}

/// Whether a fenced code block's source ends with a closing fence:
/// a line of the opening fence's character, at least as long.
fn is_closed_fence(source: &str) -> bool {
    let mut lines = source.trim_end_matches(['\n', '\r']).lines();
    let Some(opening) = lines.next().map(str::trim_start) else {
        return false;
    };
    let Some(fence_char) = opening.chars().next() else {
        return false;
    };
    let fence_len = opening.chars().take_while(|&c| c == fence_char).count();
    lines.next_back().map(str::trim).is_some_and(|closing| {
        closing.chars().take_while(|&c| c == fence_char).count() >= fence_len
            && closing.chars().all(|c| c == fence_char)
    })
}

/// Appends `plain` to `text`, joining it to text already at the end.
fn push_text(text: &mut Vec<Inline>, plain: &str) {
    if let Some(Inline::Text { text: last }) = text.last_mut() {
        last.push_str(plain);
    } else {
        text.push(Inline::Text {
            text: plain.to_string(),
        });
    }
}

fn to_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
