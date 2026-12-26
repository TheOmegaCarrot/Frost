//! The mdbook backend: a [`DocSet`] as the source of a book that an unmodified mdbook builds.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use frostlang::{RenderLimits, Value};

use crate::documents::ModuleKind;
use crate::emit::{self, Headings};
use crate::{
    Block, DocSet, Document, DocumentId, Expectation, Inline, ItemKind, Link, Outcome, PageFamily,
    References, Target,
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

/// `set` as the source of a book titled `Frost`, which an unmodified mdbook builds as it is:
/// `book.toml`, and under `src`, `SUMMARY.md` and a page for each document of the set.
///
/// The table of contents lists the introduction, the language's reference with the globals last,
/// the host's own pages under the heading `program`, the standard library, the extensions, and the host's components,
/// leaving out any with no pages.
/// `program` names the program the host's pages are about; with none, it is unused.
/// Each page is listed by its title.
/// Where that begins with its parent page's title and a `.`, the table of contents leaves that part out:
/// `ext.formats.json` is listed under `ext.formats` as `json`.
/// So too `std.` among the standard library and `ext.` among the extensions, whose headings say as much.
///
/// The pages are laid out by what they document:
/// `intro/` and `lang/` hold the pages about the language, as `lang/overview.md`, and `globals.md` the globals;
/// `program/` holds the host's own pages, as `program/frost.md`;
/// `std/` and `ext/` hold the standard library's modules and the extensions, as `ext/uuid.md`,
/// and `host/` the host's components.
/// A page under another sits in a directory named for it, as `lang/types/numbers.md`,
/// and the document of a namespace under its module's, as `ext/formats/json.md`.
/// A capital is written as `-` and its lowercase letter, as `host/-game.md` for a component `Game`,
/// so that no two pages share a file, even where file names ignore case.
///
/// The book turns off mdbook's default preprocessors,
/// so a directive written in a page, such as `{{#include file}}`, is shown verbatim.
///
/// Each Frost link leads to the page, and the heading, of its target;
/// one without a target (see [`Link`]) is rendered as its text.
///
/// Each entry, type, and page names what links to it, from [`DocSet::references`]:
/// an entry or a type in a paragraph before any heading within it, and a page in a last section, `Referenced by`.
/// A link to a section counts as one to its page, and nothing is said to refer to itself.
pub fn render(set: &DocSet, program: &str) -> Book {
    let mut files = BTreeMap::new();
    files.insert("book.toml".to_string(), BOOK_TOML.to_string());
    files.insert("src/SUMMARY.md".to_string(), summary(set, program));
    for (document, content) in set.documents() {
        let file = page_file(document);
        let renderer = PageRenderer {
            document,
            file: &file,
            references: set.references(),
        };
        let page = renderer.page(content);
        files.insert(format!("src/{file}"), page);
    }
    Book { files }
}

/// Headings as a page of a book spells them: an entry's, type's, or named section's carries its anchor
/// (see [`entry_anchor`], [`type_anchor`], and [`section_anchor`]), and a type's names it as a type.
struct BookHeadings;

impl Headings for BookHeadings {
    // The book spells every kind's heading alike, as the source spells a Function's and a constant's.
    fn entry_heading(&self, path: &str, _: ItemKind) -> String {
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

/// The book's configuration.
///
/// The title is the language's, whatever program embeds it: that is what the book documents.
/// mdbook's default preprocessors, `links` and `index`, are off:
/// `links` would follow the directives a page shows, even in code, as `{{#include file}}`;
/// `index` would make a page named `readme`, in any case, its directory's `index`, breaking links to it.
/// Smart punctuation, which in prose curls quotes and makes `...` an ellipsis and `--` a dash,
/// is mdbook's default, stated so as not to depend on that.
const BOOK_TOML: &str = r#"[book]
title = "Frost"

[build]
use-default-preprocessors = false

[output.html]
smart-punctuation = true
"#;

/// The path of `document`'s page, within the book's `src` directory: no other document's, even ignoring case.
fn page_file(document: &DocumentId) -> String {
    match document {
        DocumentId::Globals => "globals.md".to_string(),
        DocumentId::Page { family, name } => {
            format!("{}/{}.md", page_directory(*family), file_path(name))
        }
        DocumentId::Module { path } => format!("{}.md", module_directory(path)),
        DocumentId::Namespace { module, namespace } => {
            format!("{}/{}.md", module_directory(module), file_path(namespace))
        }
    }
}

/// `path`, a document's or a part of one, as a file's path: a directory for each segment but the last,
/// and each capital as `-` and its lowercase letter, as `-game-api` for `GameApi`.
///
/// So paths differing only in case, as those of host components `Game` and `game`,
/// have files of their own even on a filesystem ignoring case.
/// A path is ASCII and holds no `-`, so no two are spelled alike.
fn file_path(path: &str) -> String {
    let mut file = String::with_capacity(path.len());
    for c in path.chars() {
        match c {
            '.' => file.push('/'),
            c if c.is_ascii_uppercase() => {
                file.push('-');
                file.push(c.to_ascii_lowercase());
            }
            c => file.push(c),
        }
    }
    file
}

/// The directory of the pages of `family`, within the book's `src` directory.
/// No module's page is in a directory of these names.
/// The host's pages go in `program/`, not `host/` after their prefix, since `host/` holds the host's components.
fn page_directory(family: PageFamily) -> &'static str {
    match family {
        PageFamily::Introduction => "intro",
        PageFamily::Language => "lang",
        PageFamily::Host => "program",
    }
}

/// The directory of the module at `path`, and of its namespaces' pages, within the book's `src` directory:
/// `std/math` for `std.math`, `ext/uuid` for `ext.uuid`, and `host/<name>` for a host's component.
fn module_directory(path: &str) -> String {
    let directory = file_path(path);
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
    /// The host's own pages.
    Program,
    Std,
    Ext,
    /// The host's components.
    Host,
}

impl Part {
    /// The part listing `document`.
    fn of(document: &DocumentId) -> Self {
        match document {
            DocumentId::Globals => Self::Globals,
            DocumentId::Page { family, .. } => match family {
                PageFamily::Introduction => Self::Introduction,
                PageFamily::Language => Self::Language,
                PageFamily::Host => Self::Program,
            },
            DocumentId::Module { path } | DocumentId::Namespace { module: path, .. } => {
                match ModuleKind::of(path) {
                    ModuleKind::Std => Self::Std,
                    ModuleKind::Ext => Self::Ext,
                    ModuleKind::Host => Self::Host,
                }
            }
        }
    }

    /// The part whose heading this part is listed under: the globals are listed at the end of the language reference.
    fn headed_by(self) -> Self {
        match self {
            Self::Globals => Self::Language,
            part => part,
        }
    }

    /// The heading of this part, the host's pages being about `program`.
    /// Only a part that heads itself (is its own [`headed_by`](Self::headed_by)) is titled;
    /// `Globals` is listed under the language reference's heading.
    fn title(self, program: &str) -> &str {
        match self {
            Self::Introduction => "Introduction",
            Self::Language | Self::Globals => "Language reference",
            Self::Program => program,
            Self::Std => "Standard library",
            Self::Ext => "Extensions",
            Self::Host => "Host",
        }
    }

    /// What the path of every module in this part begins with, before a `.`, which its heading already tells the reader.
    fn root(self) -> Option<&'static str> {
        match self {
            Self::Std => Some("std"),
            Self::Ext => Some("ext"),
            Self::Introduction | Self::Language | Self::Globals | Self::Program | Self::Host => {
                None
            }
        }
    }
}

/// The book's table of contents: under a heading for each part, a link to each of its pages,
/// the host's pages headed `program`.
/// The globals are listed at the end of the language reference, and parts with no pages are left out.
fn summary(set: &DocSet, program: &str) -> String {
    let mut namespaces: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (document, _) in set.documents() {
        if let DocumentId::Namespace { module, namespace } = document {
            namespaces.entry(module).or_default().insert(namespace);
        }
    }
    let mut parts: BTreeMap<Part, Vec<String>> = BTreeMap::new();
    // The title of each page the current one is nested under, outermost first.
    let mut ancestors: Vec<&str> = Vec::new();
    for (document, content) in set.documents() {
        let part = Part::of(document);
        let depth = depth(document, &namespaces);
        ancestors.truncate(depth);
        let parent = ancestors.last().copied().or(part.root());
        let item = format!(
            "{}- [{}]({})",
            "    ".repeat(depth),
            emit::link_text(title_under(parent, &content.title)),
            page_file(document)
        );
        parts.entry(part).or_default().push(item);
        ancestors.push(&content.title);
    }
    let mut headed: BTreeMap<Part, Vec<String>> = BTreeMap::new();
    for (part, items) in parts {
        headed.entry(part.headed_by()).or_default().extend(items);
    }
    let mut summary = String::from("# Summary\n");
    for (part, items) in headed {
        let title = emit::heading_text(part.title(program));
        summary.push_str(&format!("\n# {title}\n\n{}\n", items.join("\n")));
    }
    summary
}

/// `title` as the table of contents lists it under `parent`, a page's title or a part's root, if any:
/// without `parent` and a `.`, where it begins with them, as `json` for `ext.formats.json` under `ext.formats`.
fn title_under<'a>(parent: Option<&str>, title: &'a str) -> &'a str {
    parent
        .and_then(|parent| title.strip_prefix(parent)?.strip_prefix('.'))
        .unwrap_or(title)
}

/// How deeply the table of contents nests `document`'s entry: under its parent page, or under its module and any namespace holding it.
/// `namespaces` holds each module's namespaces with documents of their own.
///
/// Indenting an entry by its depth nests it under the nearest less indented entry before it,
/// which is its parent, since its parent comes just before its parent's other descendants:
/// for a page, by the rule for the order of a family's pages, which a set holds (see [`DocSet::build`]);
/// for a namespace, by path order, in which each namespace comes just before those within it.
fn depth(document: &DocumentId, namespaces: &BTreeMap<&str, BTreeSet<&str>>) -> usize {
    match document {
        DocumentId::Globals | DocumentId::Module { .. } => 0,
        // The dots of a page's name separate its ancestors.
        DocumentId::Page { name, .. } => name.matches('.').count(),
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
    document: &'a DocumentId,
    // The path of the page, within the book's `src` directory.
    file: &'a str,
    // The references of the whole set.
    references: &'a References,
}

impl PageRenderer<'_> {
    /// The page holding `content`, the document's.
    fn page(&self, content: &Document) -> String {
        let summary = self.inlines(&content.summary);
        let mut body = self.blocks(&content.body);
        body.extend(self.page_references());
        emit::document(&content.title, &summary, &body, &BookHeadings)
    }

    /// The section saying what links to this page or a section of it, if anything else does.
    fn page_references(&self) -> Option<Block> {
        let page = Target::Document {
            document: self.document.clone(),
        };
        let to_sections = self
            .references
            .iter()
            .filter(|(target, _)| {
                matches!(target, Target::Section { document, .. } if document == self.document)
            })
            .flat_map(|(_, referrers)| referrers);
        // A set, as one referrer may link to both the page and its sections.
        let referrers: BTreeSet<&Target> = self
            .references
            .referenced_by(&page)
            .chain(to_sections)
            .filter(|&referrer| *referrer != page)
            .collect();
        let links = self.referrer_links(referrers)?;
        Some(Block::Section {
            title: vec![Inline::Text {
                text: "Referenced by".to_string(),
            }],
            name: None,
            content: vec![Block::Paragraph { text: links }],
        })
    }

    /// `body`, that of the entry or type `item`, as the book shows it,
    /// with a paragraph naming what else links to `item`, if anything does.
    fn item_body(&self, item: &Target, body: &[Block]) -> Vec<Block> {
        let mut body = self.blocks(body);
        let referrers = self
            .references
            .referenced_by(item)
            .filter(|&referrer| referrer != item);
        if let Some(links) = self.referrer_links(referrers) {
            let mut text = vec![Inline::Text {
                text: "Referenced by: ".to_string(),
            }];
            text.extend(links);
            // The paragraph goes before any heading within the item: under one, it would seem to be about that heading's subject.
            let end_of_own_text = body
                .iter()
                .position(begins_with_heading)
                .unwrap_or(body.len());
            body.insert(end_of_own_text, Block::Paragraph { text });
        }
        body
    }

    /// A link to each of `referrers`, separated by commas; `None` for no referrers.
    fn referrer_links<'t>(
        &self,
        referrers: impl IntoIterator<Item = &'t Target>,
    ) -> Option<Vec<Inline>> {
        let mut links = Vec::new();
        for referrer in referrers {
            if !links.is_empty() {
                links.push(Inline::Text {
                    text: ", ".to_string(),
                });
            }
            links.push(Inline::Link {
                target: Link::Url {
                    url: self.url(referrer),
                },
                // Not its title: pages of different families may share one.
                text: vec![Inline::Code {
                    code: referrer.path(),
                }],
            });
        }
        (!links.is_empty()).then_some(links)
    }

    /// `blocks` as a book shows them: links leading within the book, and examples as code showing their expectations.
    fn blocks(&self, blocks: &[Block]) -> Vec<Block> {
        blocks.iter().map(|block| self.block(block)).collect()
    }

    fn block(&self, block: &Block) -> Block {
        match block {
            Block::Paragraph { text } => Block::Paragraph {
                text: self.inlines(text),
            },
            Block::Example { code, expect } => Block::Code {
                language: Some("frost".to_string()),
                code: example_code(code, expect.as_ref()),
            },
            Block::Code { .. } => block.clone(),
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
                item_kind,
                summary,
                body,
            } => Block::Entry {
                path: path.clone(),
                item_kind: *item_kind,
                summary: self.inlines(summary),
                body: self.item_body(
                    &Target::Entry {
                        document: self.document.clone(),
                        path: path.clone(),
                    },
                    body,
                ),
            },
            Block::Type {
                name,
                summary,
                body,
            } => Block::Type {
                name: name.clone(),
                summary: self.inlines(summary),
                body: self.item_body(
                    &Target::Type {
                        document: self.document.clone(),
                        name: name.clone(),
                    },
                    body,
                ),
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

    /// `inlines` with each Frost link leading within the book, or as its text where it has no target.
    fn inlines(&self, inlines: &[Inline]) -> Vec<Inline> {
        join_text(
            inlines
                .iter()
                .flat_map(|inline| self.inline(inline))
                .collect(),
        )
    }

    fn inline(&self, inline: &Inline) -> Vec<Inline> {
        match inline {
            Inline::Text { .. } | Inline::Code { .. } => vec![inline.clone()],
            Inline::Emphasis { text } => vec![Inline::Emphasis {
                text: self.inlines(text),
            }],
            Inline::Strong { text } => vec![Inline::Strong {
                text: self.inlines(text),
            }],
            Inline::Link { target, text } => {
                let url = match target {
                    Link::Url { url } => url.clone(),
                    Link::Frost {
                        target: Some(target),
                        ..
                    }
                    | Link::Section {
                        target: Some(target),
                        ..
                    } => self.url(target),
                    Link::Frost { target: None, .. } | Link::Section { target: None, .. } => {
                        return self.inlines(text);
                    }
                };
                vec![Inline::Link {
                    target: Link::Url { url },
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

/// Whether `block` begins with a heading.
fn begins_with_heading(block: &Block) -> bool {
    matches!(
        block,
        Block::Section { .. } | Block::Entry { .. } | Block::Type { .. }
    )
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
