//! The mdbook backend: a [`DocSet`] as the source of a book that an unmodified mdbook builds.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use frostlang::{RenderLimits, Value};

use crate::emit::{self, Headings};
use crate::{
    Block, DocSet, Document, DocumentId, Expectation, Inline, LinkTarget, Outcome, ResolvedLink,
    Target,
};

/// The source of a book: its files, by their paths within the book's root directory.
///
/// Make one with [`render`], and write it out with [`write_to`](Self::write_to).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Book {
    files: BTreeMap<String, String>,
}

impl Book {
    /// Each file, by its path within the book's root directory, with `/` between components, in path order.
    pub fn files(&self) -> impl Iterator<Item = (&str, &str)> {
        self.files
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
    }

    /// Writes each file under `root`, making directories as needed, and leaving any other file there as it is.
    pub fn write_to(&self, root: &Path) -> std::io::Result<()> {
        for (path, text) in &self.files {
            let file = root.join(path);
            if let Some(directory) = file.parent() {
                std::fs::create_dir_all(directory)?;
            }
            std::fs::write(file, text)?;
        }
        Ok(())
    }
}

/// `set` as the source of a book titled `title`, which an unmodified mdbook builds as it is:
/// `book.toml`, and under `src`, `SUMMARY.md` and a page for each document of the set.
///
/// The pages are laid out by what they document:
/// `intro/` and `lang/` hold the pages about the language, as `lang/overview.md`, and `globals.md` the globals;
/// `std/` and `ext/` hold the standard library's modules and the extensions, as `ext/uuid.md`,
/// and `host/` the host's components.
/// The document of a namespace sits under its module's, as `ext/formats/json.md`.
///
/// Each Frost link leads to the page, and the heading, of its target;
/// a link to something the set leaves out (see [`ResolvedLink::Frost`] and [`ResolvedLink::Section`]) is rendered as its text.
pub fn render(set: &DocSet, title: &str) -> Book {
    let mut files = BTreeMap::new();
    files.insert("book.toml".to_string(), book_toml(title));
    files.insert("src/SUMMARY.md".to_string(), summary(set));
    for (document, content) in set.documents() {
        let file = page_file(&document);
        let page = PageRenderer { file: &file }.page(content);
        files.insert(format!("src/{file}"), page);
    }
    Book { files }
}

/// Headings as a page of a book spells them: an entry's, type's, or named section's carries its anchor
/// (see [`entry_anchor`], [`type_anchor`], and [`section_anchor`]), and a type's names it as a type.
struct BookHeadings;

impl Headings for BookHeadings {
    fn entry_heading(&self, path: &str) -> String {
        format!(
            "{} {{#{}}}",
            emit::heading_code_span(path),
            entry_anchor(path)
        )
    }

    fn type_heading(&self, name: &str) -> String {
        format!(
            "Type {} {{#{}}}",
            emit::heading_code_span(name),
            type_anchor(name)
        )
    }

    fn section_heading(&self, title: String, name: Option<&str>) -> String {
        match name {
            Some(name) => format!("{title} {{#{}}}", section_anchor(name)),
            None => title,
        }
    }
}

// Anchors hold a `.`, which no heading id mdbook makes from a heading's text does, so they never collide with those.

/// The anchor of an entry's heading: `item.` and its path, as `item.rng.int`.
fn entry_anchor(path: &str) -> String {
    format!("item.{path}")
}

/// The anchor of a type's heading: `type.` and its name, as `type.rng`.
fn type_anchor(name: &str) -> String {
    format!("type.{name}")
}

/// The anchor of a section's heading: `section.` and its name, as `section.rest-parameters`.
fn section_anchor(name: &str) -> String {
    format!("section.{name}")
}

/// The book's configuration, naming its title.
// TODO: mdbook's `smart-punctuation`, on by default, rewrites quotes, `...`, and `--` in prose;
// whether to set `[output.html] smart-punctuation = false` waits for real content (FROST-6.6).
fn book_toml(title: &str) -> String {
    format!("[book]\ntitle = {}\n", toml_string(title))
}

/// `text` as a TOML basic string.
fn toml_string(text: &str) -> String {
    let mut quoted = String::from('"');
    for c in text.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

/// The path of `document`'s page, within the book's `src` directory.
// TODO: mdbook makes a page named `readme`, in any case, its directory's `index`, breaking links to it;
// and names differing only in case, as host components `Game` and `game`, share a file on a filesystem ignoring case.
fn page_file(document: &DocumentId) -> String {
    match document {
        DocumentId::Globals => "globals.md".to_string(),
        DocumentId::Page { path } => format!("{}.md", path.replace('.', "/")),
        DocumentId::Module { path } => format!("{}.md", module_directory(path)),
        DocumentId::Namespace { module, namespace } => {
            format!(
                "{}/{}.md",
                module_directory(module),
                namespace.replace('.', "/")
            )
        }
    }
}

/// What a module is, by the path a script imports it by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ModuleKind {
    /// A standard library module, as `std.math`.
    Std,
    /// An extension, as `ext.uuid`.
    Ext,
    /// A host's component, any other.
    Host,
}

impl ModuleKind {
    fn of(path: &str) -> Self {
        if path.starts_with("std.") {
            Self::Std
        } else if path.starts_with("ext.") {
            Self::Ext
        } else {
            Self::Host
        }
    }
}

/// The directory of the module at `path`, and of its namespaces' pages, within the book's `src` directory:
/// `std/math` for `std.math`, `ext/uuid` for `ext.uuid`, and `host/<name>` for a host's component.
fn module_directory(path: &str) -> String {
    let directory = path.replace('.', "/");
    match ModuleKind::of(path) {
        ModuleKind::Std | ModuleKind::Ext => directory,
        ModuleKind::Host => format!("host/{directory}"),
    }
}

/// The path of the file `to` relative to the directory of the file `from`, both given relative to the same directory.
fn relative(from: &str, to: &str) -> String {
    let from_directory: Vec<&str> = match from.rsplit_once('/') {
        Some((directory, _)) => directory.split('/').collect(),
        None => Vec::new(),
    };
    let to: Vec<&str> = to.split('/').collect();
    let shared = from_directory
        .iter()
        .zip(&to)
        .take_while(|(from, to)| from == to)
        .count();
    let up = "../".repeat(from_directory.len() - shared);
    format!("{up}{}", to[shared..].join("/"))
}

/// A part of the book's table of contents, in the order the parts come.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Introduction,
    Language,
    Globals,
    Std,
    Ext,
    Host,
}

impl Part {
    /// The part listing `document`.
    fn of(document: &DocumentId) -> Self {
        match document {
            DocumentId::Globals => Self::Globals,
            DocumentId::Page { path } if path.starts_with("intro.") => Self::Introduction,
            DocumentId::Page { .. } => Self::Language,
            DocumentId::Module { path } | DocumentId::Namespace { module: path, .. } => {
                match ModuleKind::of(path) {
                    ModuleKind::Std => Self::Std,
                    ModuleKind::Ext => Self::Ext,
                    ModuleKind::Host => Self::Host,
                }
            }
        }
    }

    /// The part's heading. The globals are listed at the end of the language reference, under its heading.
    fn title(self) -> &'static str {
        match self {
            Self::Introduction => "Introduction",
            Self::Language | Self::Globals => "Language reference",
            Self::Std => "Standard library",
            Self::Ext => "Extensions",
            Self::Host => "Host",
        }
    }
}

/// The book's table of contents: under a heading for each part, a link to each of its pages.
/// The globals are listed at the end of the language reference, and parts with no pages are left out.
fn summary(set: &DocSet) -> String {
    let documents: Vec<(DocumentId, &Document<ResolvedLink>)> = set.documents().collect();
    let mut namespaces: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (document, _) in &documents {
        if let DocumentId::Namespace { module, namespace } = document {
            namespaces.entry(module).or_default().insert(namespace);
        }
    }
    let mut parts: BTreeMap<Part, Vec<String>> = BTreeMap::new();
    for (document, content) in &documents {
        let item = format!(
            "{}- [{}]({})",
            "    ".repeat(depth(document, &namespaces)),
            emit::link_text(&content.title),
            page_file(document)
        );
        parts.entry(Part::of(document)).or_default().push(item);
    }
    // Consecutive parts sharing a heading are listed under it once.
    let mut headed: Vec<(&str, Vec<String>)> = Vec::new();
    for (part, items) in parts {
        match headed.last_mut() {
            Some((title, listed)) if *title == part.title() => listed.extend(items),
            _ => headed.push((part.title(), items)),
        }
    }
    let mut summary = String::from("# Summary\n");
    for (title, items) in headed {
        summary.push_str(&format!("\n# {title}\n\n{}\n", items.join("\n")));
    }
    summary
}

/// How deeply the table of contents nests `document`'s entry: under its parent page, or under its module and any namespace holding it.
/// `namespaces` holds each module's namespaces with documents of their own.
///
/// Indenting an entry by its depth nests it under the nearest less indented entry before it,
/// which is its parent, since its parent comes just before its parent's other descendants:
/// for a page, by the rule for the order of the core's pages (see [`frostlang::docs::introduction`]);
/// for a namespace, by path order, in which each namespace comes just before those within it.
fn depth(document: &DocumentId, namespaces: &BTreeMap<&str, BTreeSet<&str>>) -> usize {
    match document {
        DocumentId::Globals | DocumentId::Module { .. } => 0,
        // The path is `intro.` or `lang.` and the page's name, whose dots separate its ancestors.
        DocumentId::Page { path } => path.matches('.').count() - 1,
        DocumentId::Namespace { module, namespace } => {
            let documented_ancestors = namespaces[module.as_str()]
                .iter()
                .filter(|other| namespace.starts_with(&format!("{other}.")))
                .count();
            1 + documented_ancestors
        }
    }
}

/// Renders the page of one document of a set.
struct PageRenderer<'a> {
    // The path of the page, within the book's `src` directory.
    file: &'a str,
}

impl PageRenderer<'_> {
    /// The page holding `content`, the document's.
    fn page(&self, content: &Document<ResolvedLink>) -> String {
        let summary = self.inlines(&content.summary);
        let body = self.blocks(&content.body);
        escape_directives(&emit::document(
            &content.title,
            &summary,
            &body,
            &BookHeadings,
        ))
    }

    /// `blocks` as a book shows them: links leading within the book, and examples as code showing their expectations.
    fn blocks(&self, blocks: &[Block<ResolvedLink>]) -> Vec<Block> {
        blocks.iter().map(|block| self.block(block)).collect()
    }

    fn block(&self, block: &Block<ResolvedLink>) -> Block {
        match block {
            Block::Paragraph { text } => Block::Paragraph {
                text: self.inlines(text),
            },
            Block::Example { code, expect } => Block::Code {
                language: Some("frost".to_string()),
                code: example_code(code, expect.as_ref()),
            },
            Block::Code { language, code } => Block::Code {
                language: language.clone(),
                code: code.clone(),
            },
            // Not marked as Frost: a signature line is not code to run, and `...name` is no Frost expression.
            Block::Signature { path, forms } => Block::Code {
                language: None,
                code: emit::signature_lines(path, forms),
            },
            Block::Section {
                title,
                name,
                content,
            } => Block::Section {
                title: self.inlines(title),
                name: name.clone(),
                content: self.blocks(content),
            },
            Block::Entry {
                path,
                summary,
                body,
            } => Block::Entry {
                path: path.clone(),
                summary: self.inlines(summary),
                body: self.blocks(body),
            },
            Block::Type {
                name,
                summary,
                body,
            } => Block::Type {
                name: name.clone(),
                summary: self.inlines(summary),
                body: self.blocks(body),
            },
            Block::List { ordered, items } => Block::List {
                ordered: *ordered,
                items: items.iter().map(|item| self.blocks(item)).collect(),
            },
            Block::Table {
                alignments,
                header,
                rows,
            } => Block::Table {
                alignments: alignments.clone(),
                header: header.iter().map(|cell| self.inlines(cell)).collect(),
                rows: rows
                    .iter()
                    .map(|row| row.iter().map(|cell| self.inlines(cell)).collect())
                    .collect(),
            },
        }
    }

    /// `inlines` with each Frost link leading within the book, or as its text where unavailable.
    fn inlines(&self, inlines: &[Inline<ResolvedLink>]) -> Vec<Inline> {
        join_text(
            inlines
                .iter()
                .flat_map(|inline| self.inline(inline))
                .collect(),
        )
    }

    fn inline(&self, inline: &Inline<ResolvedLink>) -> Vec<Inline> {
        match inline {
            Inline::Text { text } => vec![Inline::Text { text: text.clone() }],
            Inline::Code { code } => vec![Inline::Code { code: code.clone() }],
            Inline::Emphasis { text } => vec![Inline::Emphasis {
                text: self.inlines(text),
            }],
            Inline::Strong { text } => vec![Inline::Strong {
                text: self.inlines(text),
            }],
            Inline::Link { target, text } => {
                let url = match target {
                    ResolvedLink::Url { url } => url.clone(),
                    ResolvedLink::Frost {
                        target: Some(target),
                        ..
                    }
                    | ResolvedLink::Section {
                        target: Some(target),
                        ..
                    } => self.url(target),
                    ResolvedLink::Frost { target: None, .. }
                    | ResolvedLink::Section { target: None, .. } => return self.inlines(text),
                };
                vec![Inline::Link {
                    target: LinkTarget::Url { url },
                    text: self.inlines(text),
                }]
            }
        }
    }

    /// The link from this page to `target`.
    fn url(&self, target: &Target) -> String {
        let (document, anchor) = match target {
            Target::Document { document } => (document, None),
            Target::Entry { document, path } => (document, Some(entry_anchor(path))),
            Target::Type { document, name } => (document, Some(type_anchor(name))),
            Target::Section { document, name } => (document, Some(section_anchor(name))),
        };
        let file = page_file(document);
        match anchor {
            Some(anchor) if file == self.file => format!("#{anchor}"),
            Some(anchor) => format!("{}#{anchor}", relative(self.file, &file)),
            None => relative(self.file, &file),
        }
    }
}

/// `page`, a page's Markdown, with mdbook's directives, as `{{#include file}}`, escaped, so that mdbook shows them rather than following them.
///
/// mdbook looks for directives in a page's raw text, line by line, code included; text never holds one, its `{` being escaped.
/// It shows an escaped directive, `\{{#` up to the last `}}` of its line, without the `\`.
/// So on each line, only the first `{{#` with a `}}` after it is escaped: the rest of the line up to that `}}` is shown as it is.
/// A `{{#` with no `}}` after it on its line is no directive, and a `\` before it would be shown.
// TODO: mdbook also follows a directive with whitespace after its `{{`, as `{{ #include file}}`, or with its `}}` on a later line,
// which no escape stops.
fn escape_directives(page: &str) -> String {
    page.split_inclusive('\n')
        .map(|line| {
            let directive = line
                .match_indices("{{#")
                .map(|(start, _)| start)
                .find(|&start| line[start..].contains("}}"));
            match directive {
                Some(start) => format!("{}\\{}", &line[..start], &line[start..]),
                None => line.to_string(),
            }
        })
        .collect()
}

/// `inlines` with each run of adjacent text, or of adjacent code, joined into one,
/// as the emitter writes each piece without regard to a neighbour of its kind.
/// Text is escaped by where it falls in a line; two code spans side by side would read as one.
fn join_text(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut joined: Vec<Inline> = Vec::with_capacity(inlines.len());
    for inline in inlines {
        match (joined.last_mut(), inline) {
            (Some(Inline::Text { text: previous }), Inline::Text { text })
            | (Some(Inline::Code { code: previous }), Inline::Code { code: text }) => {
                previous.push_str(&text);
            }
            (_, inline) => joined.push(inline),
        }
    }
    joined
}

/// An example's code, followed by what running it is expected to do, as Frost comments:
/// `# prints: ` and each line printed, then `# => ` and the result or the error's fragments.
/// An illustrative example is its code alone.
fn example_code(code: &str, expect: Option<&Expectation>) -> String {
    let Some(expect) = expect else {
        return code.to_string();
    };
    let printed = expect
        .printed
        .iter()
        .flatten()
        .map(|text| format!("# prints: {}", printed_text(text)));
    let outcome = match &expect.outcome {
        Outcome::Result(value) => format!("# => {}", literal(value)),
        Outcome::Raises(fragments) => {
            let fragments: Vec<String> = fragments
                .iter()
                .map(|fragment| literal(&Value::from(fragment.as_str())))
                .collect();
            format!("# => error mentioning {}", fragments.join(", "))
        }
    };
    std::iter::once(code.to_string())
        .chain(printed)
        .chain(std::iter::once(outcome))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text of one `print`, as it was printed, or as a Frost String where it spans lines, which a comment cannot.
fn printed_text(text: &str) -> String {
    if text.contains(['\n', '\r']) {
        literal(&Value::from(text))
    } else {
        text.to_string()
    }
}

/// `value` as Frost source, uncut.
fn literal(value: &Value) -> String {
    value.to_debug_string_within(RenderLimits::UNLIMITED)
}
