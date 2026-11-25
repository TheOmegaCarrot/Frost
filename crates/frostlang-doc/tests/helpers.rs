//! Shorthand constructors for the IR nodes the tests build most often.

use frostlang_doc::{Block, Inline};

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
