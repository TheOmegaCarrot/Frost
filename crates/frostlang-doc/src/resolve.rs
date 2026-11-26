//! Resolving Frost links among the documents of an assembly.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use frostlang::Stdlib;
use frostlang::stdlib::StdlibConfig;

use crate::documents::{Completeness, Documents, module_id, namespace_id};
use crate::failure::Candidate;
use crate::place::{DocumentId, Target};
use crate::walk::Contents;
use crate::{Disambiguator, Document, LinkTarget};

#[cfg(test)]
mod admits_tests;

/// What a Frost link resolves to, from [`DocSet::resolve`](crate::DocSet::resolve).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// What it points to.
    Found(Target),
    /// Something a set assembled [`from_importer`](crate::DocSet::from_importer) leaves out:
    /// an entry naming nothing the configuration provides, a namespace it lacks,
    /// or a standard library module or extension it does not provide.
    /// Not a failure: a renderer shows the link's text without the link.
    Unavailable,
    /// Nothing.
    Broken,
    /// Several things, each of which it may point to.
    Ambiguous(Vec<Target>),
}

/// What Frost links resolve to among the documents of a set.
#[derive(Clone, Debug)]
pub(crate) struct Resolver {
    // What a link may name relative to the globals, or to a module, keyed by the globals' document or the module's own:
    // each name with what it names, wherever among the module's documents that is:
    // at most one item (an entry or a namespace's document) and one type.
    names: BTreeMap<DocumentId, BTreeMap<String, Vec<Target>>>,
    // The path of every page about the language.
    pages: BTreeSet<String>,
    completeness: Completeness,
    // What was dropped from each module, by import path: the paths of entries and types, and the namespaces whose documents were dropped.
    dropped: BTreeMap<String, BTreeSet<String>>,
}

impl Resolver {
    /// What links resolve to among `documents`, from a set of `completeness` that dropped `dropped` from its modules.
    pub(crate) fn new(
        documents: &Documents<LinkTarget>,
        completeness: Completeness,
        dropped: BTreeMap<String, BTreeSet<String>>,
    ) -> Self {
        let pages = documents
            .pages()
            .filter_map(|(page, _)| match page {
                DocumentId::Page { path } => Some(path),
                _ => None,
            })
            .collect();
        Self {
            names: link_names(documents),
            pages,
            completeness,
            dropped,
        }
    }

    /// What the Frost link to `path` with `disambiguator`, written in `from`, points to (see [`DocSet::resolve`](crate::DocSet::resolve)).
    pub(crate) fn resolve_link(
        &self,
        from: &DocumentId,
        disambiguator: Option<Disambiguator>,
        path: &str,
    ) -> Resolution {
        self.resolve_within(scope_of(from).as_ref(), disambiguator, path)
    }

    /// What the Frost link to `path` with `disambiguator` points to,
    /// written in a document of `scope`, the globals' document or a module's own, or of none, as a page is.
    pub(crate) fn resolve_within(
        &self,
        scope: Option<&DocumentId>,
        disambiguator: Option<Disambiguator>,
        path: &str,
    ) -> Resolution {
        let admitted = |targets: &[Target]| -> Vec<Target> {
            targets
                .iter()
                .filter(|target| admits(disambiguator, target))
                .cloned()
                .collect()
        };
        let named_in = |scope: &DocumentId| {
            let named = self.names.get(scope).and_then(|names| names.get(path));
            admitted(named.map_or(&[], Vec::as_slice))
        };
        if disambiguator == Some(Disambiguator::Global) {
            return found(named_in(&DocumentId::Globals)).unwrap_or(Resolution::Broken);
        }
        if let Some(resolution) = scope.and_then(|scope| found(named_in(scope))) {
            return resolution;
        }
        // Relative first even for what the configuration dropped: the link means that, not a namesake.
        if let Some(module) = scope.and_then(DocumentId::module)
            && self.is_dropped(module, path)
        {
            return Resolution::Unavailable;
        }
        found(admitted(&self.absolute_targets(path))).unwrap_or_else(|| {
            if self.is_unavailable(path) {
                Resolution::Unavailable
            } else {
                Resolution::Broken
            }
        })
    }

    /// `targets`, which a link to `path` written in `from` may point to, each with the disambiguators reaching it alone.
    pub(crate) fn candidates(
        &self,
        from: &DocumentId,
        path: &str,
        targets: Vec<Target>,
    ) -> Vec<Candidate> {
        targets
            .into_iter()
            .map(|target| {
                let reached = Resolution::Found(target.clone());
                let disambiguators = Disambiguator::ALL
                    .into_iter()
                    .filter(|&disambiguator| {
                        self.resolve_link(from, Some(disambiguator), path) == reached
                    })
                    .collect();
                Candidate {
                    target,
                    disambiguators,
                }
            })
            .collect()
    }

    /// The import path of every module, in path order.
    fn modules(&self) -> impl Iterator<Item = &str> {
        self.names.keys().filter_map(|scope| match scope {
            DocumentId::Module { path } => Some(path.as_str()),
            _ => None,
        })
    }

    fn has_module(&self, path: &str) -> bool {
        self.names.contains_key(&module_id(path))
    }

    fn absolute_targets(&self, path: &str) -> Vec<Target> {
        let global = self.names[&DocumentId::Globals]
            .get(path)
            .into_iter()
            .flatten()
            .cloned();
        let modules = self.modules().flat_map(|module| {
            let own = module_id(module);
            if path == module {
                return vec![Target::Document { document: own }];
            }
            path_within(module, path)
                .and_then(|within| self.names[&own].get(within))
                .cloned()
                .unwrap_or_default()
        });
        let page = self.pages.contains(path).then(|| Target::Document {
            document: DocumentId::Page {
                path: path.to_string(),
            },
        });
        global.chain(modules).chain(page).collect()
    }

    /// Whether `within` was dropped from the module at `module`.
    fn is_dropped(&self, module: &str, within: &str) -> bool {
        self.dropped
            .get(module)
            .is_some_and(|dropped| dropped.contains(within))
    }

    /// Whether the absolute `path`, resolving to nothing, names something the set leaves out:
    /// something dropped, a standard library module the set lacks, or any extension it lacks.
    fn is_unavailable(&self, path: &str) -> bool {
        if self.completeness == Completeness::Complete {
            return false;
        }
        let dropped = self.dropped.iter().any(|(module, dropped)| {
            path_within(module, path).is_some_and(|within| dropped.contains(within))
        });
        let mut segments = path.split('.');
        let lacked_module = match (segments.next(), segments.next()) {
            (Some("std"), Some(name)) => {
                std_module_names().contains(name) && !self.has_module(&format!("std.{name}"))
            }
            (Some("ext"), Some(name)) => !self.has_module(&format!("ext.{name}")),
            _ => false,
        };
        dropped || lacked_module
    }
}

/// The globals' document, or the module's own document, that links from `document` resolve relative to, if any.
pub(crate) fn scope_of(document: &DocumentId) -> Option<DocumentId> {
    match document {
        DocumentId::Globals => Some(DocumentId::Globals),
        DocumentId::Module { path } | DocumentId::Namespace { module: path, .. } => {
            Some(module_id(path))
        }
        DocumentId::Page { .. } => None,
    }
}

/// Whether a link with `disambiguator`, if any, may point to `target`.
fn admits(disambiguator: Option<Disambiguator>, target: &Target) -> bool {
    let is_type = matches!(target, Target::Type { .. });
    match disambiguator {
        None => true,
        Some(Disambiguator::Type) => is_type,
        Some(Disambiguator::Item) => !is_type,
        Some(Disambiguator::Global) => matches!(
            target,
            Target::Entry {
                document: DocumentId::Globals,
                ..
            } | Target::Type {
                document: DocumentId::Globals,
                ..
            }
        ),
    }
}

/// The resolution of a link that may point to each of `targets`, if there are any.
fn found(mut targets: Vec<Target>) -> Option<Resolution> {
    match targets.len() {
        0 => None,
        1 => Some(Resolution::Found(targets.remove(0))),
        _ => Some(Resolution::Ambiguous(targets)),
    }
}

/// The part of `path` within `prefix`, a module or a namespace, as `seed` of `std.random.seed`, if it is within it.
pub(crate) fn path_within<'p>(prefix: &str, path: &'p str) -> Option<&'p str> {
    path.strip_prefix(prefix)?.strip_prefix('.')
}

/// What a link may name relative to the globals and to each module of `documents`, keyed by the globals' document or the module's own:
/// every entry's path and every type's name, with the document holding it, and every namespace with a document of its own.
fn link_names(
    documents: &Documents<LinkTarget>,
) -> BTreeMap<DocumentId, BTreeMap<String, Vec<Target>>> {
    let names_in = |document: DocumentId, content: &Document| {
        let contents = Contents::of(&content.summary, &content.body);
        let entries = contents.entries.iter().map(|entry| {
            let target = Target::Entry {
                document: document.clone(),
                path: entry.path.to_string(),
            };
            (entry.path.to_string(), target)
        });
        let types = contents.types.iter().map(|name| {
            let target = Target::Type {
                document: document.clone(),
                name: name.to_string(),
            };
            (name.to_string(), target)
        });
        entries.chain(types).collect::<Vec<_>>()
    };
    let globals = (
        DocumentId::Globals,
        by_name(names_in(DocumentId::Globals, &documents.globals)),
    );
    let modules = documents.modules.iter().map(|(path, module)| {
        let items = module
            .documents(path)
            .flat_map(|(document, content)| names_in(document, content));
        let namespaces = module.namespaces().map(|(namespace, _)| {
            let document = namespace_id(path, namespace);
            (namespace.to_string(), Target::Document { document })
        });
        (module_id(path), by_name(items.chain(namespaces)))
    });
    std::iter::once(globals).chain(modules).collect()
}

/// `named`, each a name with what it names, gathered by name.
fn by_name(named: impl IntoIterator<Item = (String, Target)>) -> BTreeMap<String, Vec<Target>> {
    named
        .into_iter()
        .fold(BTreeMap::new(), |mut names, (name, target)| {
            names.entry(name).or_insert_with(Vec::new).push(target);
            names
        })
}

/// The name of every standard library module, as `math` for `std.math`.
/// Unlike an extension's, a standard library module's name is known whether or not a set has it,
/// so a link to one that does not exist is broken in any set.
fn std_module_names() -> &'static BTreeSet<String> {
    static NAMES: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
        Stdlib::complete(StdlibConfig::default())
            .modules()
            .iter()
            .map(|module| module.name().to_string())
            .collect()
    });
    &NAMES
}
