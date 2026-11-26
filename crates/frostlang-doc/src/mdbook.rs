//! The mdbook backend: a [`DocSet`] as the source of a book that an unmodified mdbook builds.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use frostlang::{RenderLimits, Value};

use crate::emit::{self, Spelling, entry_anchor, type_anchor};
use crate::{
    Block, CheckError, DocSet, Document, DocumentContent, Expectation, Inline, LinkTarget, Outcome,
    Resolution, Target,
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
/// Fails as [`DocSet::check_links`] does unless every link resolves, so that the book holds no broken link.
/// A link to something the set leaves out ([`Resolution::Unavailable`]) is rendered as its text.
pub fn render(set: &DocSet, title: &str) -> Result<Book, CheckError> {
    set.check_links()?;
    let mut files = BTreeMap::new();
    files.insert("book.toml".to_string(), book_toml(title));
    files.insert("src/SUMMARY.md".to_string(), summary(set));
    for (document, content) in set.documents() {
        let file = page_file(&document);
        let page = PageRenderer {
            set,
            document: &document,
            file: &file,
        }
        .page(content);
        files.insert(format!("src/{file}"), page);
    }
    Ok(Book { files })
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
fn page_file(document: &Document) -> String {
    match document {
        Document::Globals => "globals.md".to_string(),
        Document::Page { path } => format!("{}.md", path.replace('.', "/")),
        Document::Module { path } => format!("{}.md", module_directory(path)),
        Document::Namespace { module, namespace } => {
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
    fn of(document: &Document) -> Self {
        match document {
            Document::Globals => Self::Globals,
            Document::Page { path } if path.starts_with("intro.") => Self::Introduction,
            Document::Page { .. } => Self::Language,
            Document::Module { path } | Document::Namespace { module: path, .. } => {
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
    let documents: Vec<(Document, DocumentContent)> = set.documents().collect();
    let mut namespaces: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (document, _) in &documents {
        if let Document::Namespace { module, namespace } = document {
            namespaces.entry(module).or_default().insert(namespace);
        }
    }
    let mut parts: BTreeMap<Part, Vec<String>> = BTreeMap::new();
    for (document, content) in &documents {
        let item = format!(
            "{}- [{}]({})",
            "    ".repeat(depth(document, &namespaces)),
            emit::link_text(content.title),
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
fn depth(document: &Document, namespaces: &BTreeMap<&str, BTreeSet<&str>>) -> usize {
    match document {
        Document::Globals | Document::Module { .. } => 0,
        // The path is `intro.` or `lang.` and the page's name, whose dots separate its ancestors.
        Document::Page { path } => path.matches('.').count() - 1,
        Document::Namespace { module, namespace } => {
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
    set: &'a DocSet,
    document: &'a Document,
    // The path of the page, within the book's `src` directory.
    file: &'a str,
}

impl PageRenderer<'_> {
    /// The page holding `content`, the document's.
    fn page(&self, content: DocumentContent) -> String {
        let summary = self.inlines(content.summary);
        let body = self.blocks(content.body);
        escape_directives(&emit::document(
            content.title,
            &summary,
            &body,
            Spelling::Book,
        ))
    }

    /// `blocks` as a book shows them: links resolved, and examples as code showing their expectations.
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
            Block::Section { title, content } => Block::Section {
                title: self.inlines(title),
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

    /// `inlines` with each Frost link resolved: to a link within the book, or to its text where unavailable.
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
            Inline::Link {
                target: target @ LinkTarget::Url { .. },
                text,
            } => vec![Inline::Link {
                target: target.clone(),
                text: self.inlines(text),
            }],
            Inline::Link {
                target:
                    LinkTarget::Frost {
                        path,
                        disambiguator,
                    },
                text,
            } => match self.set.resolve_link(self.document, *disambiguator, path) {
                Resolution::Found(target) => vec![Inline::Link {
                    target: LinkTarget::Url {
                        url: self.url(&target),
                    },
                    text: self.inlines(text),
                }],
                Resolution::Unavailable => self.inlines(text),
                Resolution::Broken | Resolution::Ambiguous(_) => {
                    unreachable!("the set's links are checked before its pages are rendered")
                }
            },
        }
    }

    /// The link from this page to `target`.
    fn url(&self, target: &Target) -> String {
        let (document, anchor) = match target {
            Target::Document(document) => (document, None),
            Target::Entry { document, path } => (document, Some(entry_anchor(path))),
            Target::Type { document, name } => (document, Some(type_anchor(name))),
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
