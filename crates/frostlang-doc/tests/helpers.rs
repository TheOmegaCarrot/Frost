//! Shorthand constructors for the IR nodes the tests build most often, documentation holding links,
//! and what a set's documents hold.

use frostlang::{DocSetInput, MarkdownSource, ModuleMarkdown};
use frostlang_doc::{
    Block, Disambiguator, DocSet, Document, DocumentId, Inline, Link, PageFamily, Target,
};

/// The identity of the page of `family` named `name`.
pub(crate) fn page(family: PageFamily, name: &str) -> DocumentId {
    DocumentId::Page {
        family,
        name: name.to_string(),
    }
}

/// The identity of the own document of `ext.<name>`.
pub(crate) fn extension(name: &str) -> DocumentId {
    DocumentId::Module {
        path: format!("ext.{name}"),
    }
}

/// The own document of the extension `name`, whose Markdown is `markdown`, in a set it builds in.
pub(crate) fn read_module(name: &str, markdown: &str) -> Document {
    let docs = MarkdownSource::new(name.to_string(), "a test", markdown.to_string());
    let input = DocSetInput::new().with_extension(ModuleMarkdown::new(docs));
    built_document(&input, &extension(name))
}

/// The host's page `name`, whose Markdown is `markdown`, in a set it builds in.
pub(crate) fn read_page(name: &str, markdown: &str) -> Document {
    let docs = MarkdownSource::new(name.to_string(), "a test", markdown.to_string());
    let input = DocSetInput::new().with_host_pages([docs]);
    built_document(&input, &page(PageFamily::Host, name))
}

/// `document` of the set built from `input`, which must build.
fn built_document(input: &DocSetInput, document: &DocumentId) -> Document {
    let set = DocSet::build(input).unwrap_or_else(|error| panic!("the set builds: {error}"));
    set.document(document)
        .unwrap_or_else(|| panic!("the set holds {document}"))
        .clone()
}

/// Plain text reading `content`.
pub(crate) fn text(content: &str) -> Inline {
    Inline::Text {
        text: content.to_string(),
    }
}

/// A code span holding `source`.
pub(crate) fn code(source: &str) -> Inline {
    Inline::Code {
        code: source.to_string(),
    }
}

/// Owned copies of `texts`, as an expectation's fragments or printed lines.
pub(crate) fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(ToString::to_string).collect()
}

/// A paragraph of plain text reading `content`.
pub(crate) fn paragraph(content: &str) -> Block {
    Block::Paragraph {
        text: vec![text(content)],
    }
}

/// The import path of each module `set` documents, in the order of its documents.
pub(crate) fn module_paths(set: &DocSet) -> Vec<&str> {
    set.documents()
        .filter_map(|(document, _)| match document {
            DocumentId::Module { path } => Some(path.as_str()),
            _ => None,
        })
        .collect()
}

/// The pages of `family` in `set`, in the order of its documents.
pub(crate) fn pages_of(set: &DocSet, family: PageFamily) -> Vec<&Document> {
    set.documents()
        .filter_map(|(document, content)| match document {
            DocumentId::Page { family: of, .. } if *of == family => Some(content),
            _ => None,
        })
        .collect()
}

/// A section titled `Links`, with a Frost link to each of `paths`, each a path as written after `frost:`.
pub(crate) fn links_section(paths: &[&str]) -> String {
    paths
        .iter()
        .fold(String::from("## Links\n\n"), |section, path| {
            section + &format!("- To [it](frost:{path}).\n")
        })
}

/// A host page named `linking`, with a Frost link to each of `paths` (see [`links_section`]).
pub(crate) fn linking_page(paths: &[&str]) -> MarkdownSource {
    let markdown = format!("# Linking\n\nLinks.\n\n{}", links_section(paths));
    MarkdownSource::new("linking", "the linking page", markdown)
}

/// The identity of [`linking_page`].
pub(crate) fn linking_document() -> DocumentId {
    page(PageFamily::Host, "linking")
}

/// The target of the Frost link written `path` in `document`, or `None` where it has none.
pub(crate) fn target_of(set: &DocSet, document: &DocumentId, path: &str) -> Option<Target> {
    let content = set
        .document(document)
        .unwrap_or_else(|| panic!("the set holds {document}"));
    frost_links(content)
        .into_iter()
        .find_map(|(written, target)| (written == path).then_some(target))
        .unwrap_or_else(|| panic!("{document} links to `{path}`"))
}

/// Each Frost link of `content`, in the order written: its path as written, after `frost:`, and its target.
pub(crate) fn frost_links(content: &Document) -> Vec<(String, Option<Target>)> {
    links(content)
        .into_iter()
        .filter_map(|link| match link {
            Link::Frost {
                path,
                disambiguator,
                target,
            } => {
                let prefix = disambiguator.map_or("", Disambiguator::prefix);
                Some((format!("{prefix}{path}"), target))
            }
            Link::Section {
                path,
                section,
                target,
            } => Some((format!("{path}#{section}"), target)),
            Link::Url { .. } => None,
        })
        .collect()
}

/// Each link of `content`, at any depth, in the order written.
pub(crate) fn links(content: &Document) -> Vec<Link> {
    let mut found = inline_links(&content.summary);
    found.extend(block_links(&content.body));
    found
}

fn block_links(blocks: &[Block]) -> Vec<Link> {
    blocks
        .iter()
        .flat_map(|block| match block {
            Block::Paragraph { text } => inline_links(text),
            Block::Section { title, content, .. } => {
                [inline_links(title), block_links(content)].concat()
            }
            Block::Entry { summary, body, .. } | Block::Type { summary, body, .. } => {
                [inline_links(summary), block_links(body)].concat()
            }
            Block::List { items, .. } => items.iter().flat_map(|item| block_links(item)).collect(),
            Block::Table { header, rows, .. } => header
                .iter()
                .chain(rows.iter().flatten())
                .flat_map(|cell| inline_links(cell))
                .collect(),
            Block::Example { .. } | Block::Code { .. } | Block::Signature { .. } => Vec::new(),
        })
        .collect()
}

fn inline_links(inlines: &[Inline]) -> Vec<Link> {
    inlines
        .iter()
        .flat_map(|inline| match inline {
            Inline::Text { .. } | Inline::Code { .. } => Vec::new(),
            Inline::Emphasis { text } | Inline::Strong { text } => inline_links(text),
            Inline::Link { target, text } => [vec![target.clone()], inline_links(text)].concat(),
        })
        .collect()
}

/// The name of each section in `blocks` that has one, at any depth, in the order written.
pub(crate) fn section_names(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .flat_map(|block| match block {
            Block::Section { name, content, .. } => {
                name.iter().cloned().chain(section_names(content)).collect()
            }
            Block::Entry { body, .. } | Block::Type { body, .. } => section_names(body),
            _ => Vec::new(),
        })
        .collect()
}
