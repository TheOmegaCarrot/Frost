//! Why documentation could not be read.

use frostlang::docs::MarkdownOrigin;

/// Why the Markdown of a [`MarkdownSource`](frostlang::MarkdownSource) could not be read as documentation.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IngestError {
    /// The build leaves the Markdown out (see [`frostlang::markdown_source`]).
    #[error("{origin}: the Markdown is not included in this build")]
    NotIncluded {
        /// Where the Markdown would have come from.
        origin: MarkdownOrigin,
    },
    /// The Markdown breaks a rule of the documentation format.
    #[error("{origin}, line {line}, column {column}: {message}")]
    Invalid {
        /// Where the Markdown came from.
        origin: MarkdownOrigin,
        /// The line of the problem within the Markdown, from 1.
        line: u32,
        /// The column of the problem within its line, in characters, from 1.
        column: u32,
        /// What is wrong, for the author of the Markdown.
        message: String,
    },
}
