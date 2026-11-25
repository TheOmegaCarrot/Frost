//! Places in the documentation, and what links point to.

use std::fmt;

/// One document of the documentation.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Document {
    /// The globals: the functions every script may call without importing anything.
    Globals,
    /// A module, by the path a script imports it by, as `std.math` or `ext.uuid`.
    Module {
        /// The import path.
        path: String,
    },
    /// A page about the language, by its name, as `introduction`, which links name as `lang.introduction`.
    Page {
        /// The page's name.
        name: String,
    },
}

impl fmt::Display for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Globals => f.write_str("the globals"),
            Self::Module { path } => write!(f, "`{path}`"),
            Self::Page { name } => write!(f, "`lang.{name}`"),
        }
    }
}

/// A place in the documentation: a document, and perhaps the entry or type within it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Location {
    /// The document.
    pub document: Document,
    /// The path of the innermost entry, or the name of the innermost type, holding the place, if any.
    pub item: Option<String>,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.document)?;
        if let Some(item) = &self.item {
            write!(f, ", at `{item}`")?;
        }
        Ok(())
    }
}

/// What a Frost link points to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Target {
    /// A whole document.
    Document(Document),
    /// An entry or type within a document of the globals or a module.
    Item {
        /// The document.
        document: Document,
        /// The entry's path or the type's name, within the document.
        path: String,
    },
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Document(document) => write!(f, "{document}"),
            Self::Item {
                document: Document::Module { path: module },
                path,
            } => write!(f, "`{module}.{path}`"),
            Self::Item { document, path } => write!(f, "`{path}` in {document}"),
        }
    }
}
