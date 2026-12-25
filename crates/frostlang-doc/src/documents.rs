//! The documents of a set, and what identifies each.

use crate::Document;
use crate::place::{DocumentId, PageFamily};
use crate::walk::Contents;

/// The documents of a set, each once, in reading order (see [`DocSet::documents`](crate::DocSet::documents)).
#[derive(Clone, Debug)]
pub(crate) struct Documents(pub(crate) Vec<(DocumentId, Document)>);

impl Documents {
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&DocumentId, &Document)> {
        self.0.iter().map(|(document, content)| (document, content))
    }

    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (&DocumentId, &mut Document)> {
        self.0
            .iter_mut()
            .map(|(document, content)| (&*document, content))
    }

    /// The content of `document`, if it is one of these.
    pub(crate) fn get(&self, document: &DocumentId) -> Option<&Document> {
        self.iter()
            .find_map(|(found, content)| (found == document).then_some(content))
    }

    /// What `document`, one of these, holds.
    pub(crate) fn contents(&self, document: &DocumentId) -> Contents<'_> {
        Contents::of(self.get(document).expect("the document is one of these"))
    }

    /// The import path of each module, in path order.
    pub(crate) fn modules(&self) -> impl Iterator<Item = &str> {
        self.iter().filter_map(|(document, _)| match document {
            DocumentId::Module { path } => Some(path.as_str()),
            _ => None,
        })
    }

    /// The documents of `scope` (see [`scope_of`]).
    pub(crate) fn of_scope(&self, scope: &DocumentId) -> impl Iterator<Item = &DocumentId> {
        self.iter()
            .map(|(document, _)| document)
            .filter(move |document| scope_of(document).as_ref() == Some(scope))
    }
}

/// The scope of `document`: what its links resolve relative to, by the globals' document or the module's own.
/// A page is in none.
pub(crate) fn scope_of(document: &DocumentId) -> Option<DocumentId> {
    match document {
        DocumentId::Globals => Some(DocumentId::Globals),
        DocumentId::Module { path } | DocumentId::Namespace { module: path, .. } => {
            Some(module_id(path))
        }
        DocumentId::Page { .. } => None,
    }
}

/// The identity of the page of `family` named `name`.
pub(crate) fn page_id(family: PageFamily, name: &str) -> DocumentId {
    DocumentId::Page {
        family,
        name: name.to_string(),
    }
}

/// The identity of the own document of the module at `path`.
pub(crate) fn module_id(path: &str) -> DocumentId {
    DocumentId::Module {
        path: path.to_string(),
    }
}

/// The identity of the document of `namespace`, within the module at `module`.
pub(crate) fn namespace_id(module: &str, namespace: &str) -> DocumentId {
    DocumentId::Namespace {
        module: module.to_string(),
        namespace: namespace.to_string(),
    }
}

/// The path links name the page of `family` named `name` by, as `lang.overview`.
/// Not part of a document's identity: it is how a link refers to that identity.
pub(crate) fn page_path(family: PageFamily, name: &str) -> String {
    format!("{}.{name}", family.prefix())
}

/// What a module is, by the path a script imports it by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModuleKind {
    /// A standard library module, as `std.math`.
    Std,
    /// An extension, as `ext.uuid`.
    Ext,
    /// A host's component, any other.
    Host,
}

impl ModuleKind {
    pub(crate) fn of(path: &str) -> Self {
        if path.starts_with("std.") {
            Self::Std
        } else if path.starts_with("ext.") {
            Self::Ext
        } else {
            Self::Host
        }
    }
}

/// The roots of paths the documentation claims, which no host component may be named:
/// `std` and `ext`, under which modules mount, and each page family's prefix.
pub(crate) fn claimed_roots() -> impl Iterator<Item = &'static str> {
    let families = PageFamily::ALL.into_iter().map(PageFamily::prefix);
    ["std", "ext"].into_iter().chain(families)
}
