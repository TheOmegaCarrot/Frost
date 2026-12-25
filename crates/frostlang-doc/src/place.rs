//! Places in the documentation, and what links point to.

use std::fmt;

use serde::Serialize;

use crate::documents::page_path;
use crate::ir::as_nullable;

/// The identity of one document of the documentation, whose content is a [`Document`](crate::Document).
///
/// Its Frost form, like the IR's, is a Map tagged by `kind`, as `{kind: 'module', path: 'ext.uuid'}` or `{kind: 'globals'}`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DocumentId {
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
    /// A page, of the introduction, of the language's reference, or of the host's own.
    /// Links name it by its family's [prefix](PageFamily::prefix), a `.`, and its name, as `lang.overview`.
    ///
    /// Its Frost form holds the family as its prefix, as `{kind: 'page', family: 'lang', name: 'overview'}`.
    Page {
        /// The pages the page is one of.
        family: PageFamily,
        /// The page's name among its family's pages: `functions`, or `functions.closures` for a page under `functions`.
        name: String,
    },
}

impl DocumentId {
    /// The import path of the module this documents part of, if it documents a module.
    pub fn module(&self) -> Option<&str> {
        match self {
            Self::Module { path } => Some(path),
            Self::Namespace { module, .. } => Some(module),
            Self::Globals | Self::Page { .. } => None,
        }
    }

    /// The path, within its module, of the namespace this is the document of, if it is a namespace's.
    pub(crate) fn namespace(&self) -> Option<&str> {
        match self {
            Self::Namespace { namespace, .. } => Some(namespace),
            Self::Globals | Self::Module { .. } | Self::Page { .. } => None,
        }
    }

    /// The document's path, as `std.math` or `lang.overview`, which links name it by.
    /// The globals' is `lang.globals`, their document being part of the language's reference.
    // TODO: no link can name the globals' document yet (FROST-6.24).
    pub(crate) fn path(&self) -> String {
        match self {
            Self::Globals => page_path(PageFamily::Language, "globals"),
            Self::Module { path } => path.clone(),
            Self::Namespace { module, namespace } => format!("{module}.{namespace}"),
            Self::Page { family, name } => page_path(*family, name),
        }
    }

    /// The full path of `item`, an entry's path or a type's name in this document: `std.time.parse`, or `map` for a global.
    fn item_path(&self, item: &str) -> String {
        // An item's own path is within its module, even in the document of a namespace.
        match self.module() {
            Some(module) => format!("{module}.{item}"),
            None => item.to_string(),
        }
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Globals => f.write_str("the globals"),
            Self::Module { .. } | Self::Namespace { .. } | Self::Page { .. } => {
                write!(f, "`{}`", self.path())
            }
        }
    }
}

/// The pages a [page](DocumentId::Page) is one of.
///
/// Its Frost form is its [prefix](Self::prefix), as `'lang'`.
// The declaration order is the contract: it is the reading order of the families,
// and so their order in `ALL`, in a set's documents, and wherever a `DocumentId` is ordered,
// as in `References` and the Frost form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PageFamily {
    /// The introduction to the language, for a newcomer (see [`DocSetInput::introduction`](frostlang::DocSetInput::introduction)).
    Introduction,
    /// The language's reference (see [`DocSetInput::language`](frostlang::DocSetInput::language)).
    Language,
    /// The host's own pages, about the program that runs scripts
    /// (see [`DocSetInput::with_host_pages`](frostlang::DocSetInput::with_host_pages)).
    Host,
}

impl PageFamily {
    /// Every family, in reading order.
    pub const ALL: [Self; 3] = [Self::Introduction, Self::Language, Self::Host];

    /// What a link to one of the family's pages begins with, before a `.` and the page's name:
    /// `intro`, `lang`, or `host`.
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Introduction => "intro",
            Self::Language => "lang",
            Self::Host => "host",
        }
    }
}

impl Serialize for PageFamily {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.prefix())
    }
}

/// A place in the documentation: a document, and perhaps the entry or type within it.
///
/// Its Frost form is a Map of its fields, `item` Null where absent.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Location {
    /// The document.
    pub document: DocumentId,
    /// The path of the innermost entry, or the name of the innermost type, holding the place, if any.
    #[serde(serialize_with = "as_nullable")]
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
///
/// Its Frost form is a Map tagged by `kind`, as `{kind: 'entry', document: {kind: 'globals'}, path: 'map'}`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target {
    /// A whole document.
    Document {
        /// The document.
        document: DocumentId,
    },
    /// An entry, within the document of the globals or of a module that documents it.
    Entry {
        /// The document.
        document: DocumentId,
        /// The entry's path: within the module, for a module's documents.
        path: String,
    },
    /// A type, within the document of the globals or of a module that documents it.
    Type {
        /// The document.
        document: DocumentId,
        /// The type's name.
        name: String,
    },
    /// A section of a document, by its name (see [`Block::Section`](crate::Block::Section)).
    Section {
        /// The document.
        document: DocumentId,
        /// The section's name.
        name: String,
    },
}

impl Target {
    /// The document that is, or holds, what this points to.
    pub fn document(&self) -> &DocumentId {
        match self {
            Self::Document { document }
            | Self::Entry { document, .. }
            | Self::Type { document, .. }
            | Self::Section { document, .. } => document,
        }
    }

    /// The full path of what this points to, a section's being its document's.
    pub(crate) fn path(&self) -> String {
        match self {
            Self::Entry { document, path } => document.item_path(path),
            Self::Type { document, name } => document.item_path(name),
            Self::Document { document } | Self::Section { document, .. } => document.path(),
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (document, item) = match self {
            Self::Document { document } => return write!(f, "{document}"),
            Self::Section { document, name } => {
                return write!(f, "the section `{name}` of {document}");
            }
            Self::Entry { document, path } => (document, path),
            Self::Type { document, name } => (document, name),
        };
        write!(f, "`{}`", document.item_path(item))?;
        if document.module().is_none() {
            write!(f, " in {document}")?;
        }
        Ok(())
    }
}
