//! Shorthand constructors for the IR nodes the tests build most often.

use frostlang_doc::{Block, DocumentId, Inline, PageFamily};

/// The identity of the page of `family` named `name`.
pub(crate) fn page(family: PageFamily, name: &str) -> DocumentId {
    DocumentId::Page {
        family,
        name: name.to_string(),
    }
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

/// The name of each section in `blocks` that has one, at any depth, in the order written.
pub(crate) fn section_names<L>(blocks: &[Block<L>]) -> Vec<String> {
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
