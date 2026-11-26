//! Places in the documentation, and what links point to.

use std::fmt;

/// One document of the documentation.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Document {
    /// The globals: the functions every script may call without importing anything.
    Globals,
    /// A module's own document, by the path a script imports the module by, as `std.math` or `ext.uuid`.
    Module {
        /// The import path.
        path: String,
    },
    /// The document of one namespace of a module, as `json` of `ext.formats`.
    Namespace {
        /// The module's import path.
        module: String,
        /// The namespace's path within the module.
        namespace: String,
    },
    /// A page about the language, by the path links name it by:
    /// `intro.<name>` for a page of the introduction, `lang.<name>` for a page of the reference.
    Page {
        /// The page's path.
        path: String,
    },
}

impl Document {
    /// The import path of the module this documents part of, if it documents a module.
    pub fn module(&self) -> Option<&str> {
        match self {
            Self::Module { path } => Some(path),
            Self::Namespace { module, .. } => Some(module),
            Self::Globals | Self::Page { .. } => None,
        }
    }
}

impl fmt::Display for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Globals => f.write_str("the globals"),
            Self::Module { path } | Self::Page { path } => write!(f, "`{path}`"),
            Self::Namespace { module, namespace } => write!(f, "`{module}.{namespace}`"),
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
    /// An entry, within the document of the globals or of a module that documents it.
    Entry {
        /// The document.
        document: Document,
        /// The entry's path: within the module, for a module's documents.
        path: String,
    },
    /// A type, within the document of the globals or of a module that documents it.
    Type {
        /// The document.
        document: Document,
        /// The type's name.
        name: String,
    },
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (document, path) = match self {
            Self::Document(document) => return write!(f, "{document}"),
            Self::Entry { document, path } => (document, path),
            Self::Type { document, name } => (document, name),
        };
        match document.module() {
            Some(module) => write!(f, "`{module}.{path}`"),
            None => write!(f, "`{path}` in {document}"),
        }
    }
}
