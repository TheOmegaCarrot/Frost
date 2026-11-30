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
    /// an entry naming nothing the configuration provides, or a section within one; a namespace it lacks;
    /// or a standard library module or extension it does not provide.
    /// Not a failure: a renderer shows the link's text without the link.
    Unavailable,
    /// Nothing.
    Broken,
    /// Several things, each of which it may point to.
    Ambiguous(Vec<Target>),
}

/// What a link to a section resolves to, recording why it fails where it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SectionResolution {
    /// The section, a [`Target::Section`].
    Found(Target),
    /// Something the set leaves out, as for [`Resolution::Unavailable`].
    Unavailable,
    /// The path names no document.
    NoDocument,
    /// The path names this document, which has no section of the name.
    NoSection(DocumentId),
    /// The path names each of these documents.
    Ambiguous(Vec<DocumentId>),
}

impl From<SectionResolution> for Resolution {
    fn from(resolution: SectionResolution) -> Self {
        match resolution {
            SectionResolution::Found(target) => Self::Found(target),
            SectionResolution::Unavailable => Self::Unavailable,
            SectionResolution::NoDocument | SectionResolution::NoSection(_) => Self::Broken,
            SectionResolution::Ambiguous(documents) => Self::Ambiguous(
                documents
                    .into_iter()
                    .map(|document| Target::Document { document })
                    .collect(),
            ),
        }
    }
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
    // The name of every section of each document.
    sections: BTreeMap<DocumentId, BTreeSet<String>>,
    completeness: Completeness,
    dropped: Dropped,
}

/// What a partial set dropped from its modules: what links to are [unavailable](Resolution::Unavailable).
#[derive(Clone, Debug, Default)]
pub(crate) struct Dropped {
    /// From each module, by import path: the paths of entries and types, and the namespaces whose documents were dropped.
    pub(crate) items: BTreeMap<String, BTreeSet<String>>,
    /// From each document kept: the names of the sections within the entries dropped.
    pub(crate) sections: BTreeMap<DocumentId, BTreeSet<String>>,
}

impl Resolver {
    /// What links resolve to among `documents`, from a set of `completeness` that dropped `dropped` from its modules.
    pub(crate) fn new(
        documents: &Documents<LinkTarget>,
        completeness: Completeness,
        dropped: Dropped,
    ) -> Self {
        let pages = documents
            .pages()
            .filter_map(|(page, _)| match page {
                DocumentId::Page { path } => Some(path),
                _ => None,
            })
            .collect();
        let mut sections = BTreeMap::new();
        for (document, content) in documents.iter() {
            let names = Contents::of(&content.summary, &content.body).sections;
            // Of two core pages sharing a path, the first wins, as `Documents::get` finds it.
            sections
                .entry(document)
                .or_insert_with(|| names.into_iter().map(str::to_string).collect());
        }
        Self {
            names: link_names(documents),
            pages,
            sections,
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
        let globals_only = disambiguator == Some(Disambiguator::Global);
        self.resolve_path(scope, globals_only, path, |target| {
            admits(disambiguator, target)
        })
    }

    /// What the link to the section named `section` of the document at `path`, written in `from`, points to
    /// (see [`DocSet::resolve_section_link`](crate::DocSet::resolve_section_link)).
    pub(crate) fn resolve_section_link(
        &self,
        from: &DocumentId,
        path: &str,
        section: &str,
    ) -> SectionResolution {
        self.resolve_section_within(scope_of(from).as_ref(), path, section)
    }

    /// What the link to the section named `section` of the document at `path` points to,
    /// written in a document of `scope`, as for [`resolve_within`](Self::resolve_within).
    pub(crate) fn resolve_section_within(
        &self,
        scope: Option<&DocumentId>,
        path: &str,
        section: &str,
    ) -> SectionResolution {
        // Each target kept is a document, which `Target::document` gives.
        let document = match self.resolve_path(scope, false, path, is_document) {
            Resolution::Found(target) => target.document().clone(),
            Resolution::Unavailable => return SectionResolution::Unavailable,
            Resolution::Broken => return SectionResolution::NoDocument,
            Resolution::Ambiguous(targets) => {
                return SectionResolution::Ambiguous(
                    targets
                        .into_iter()
                        .map(|target| target.document().clone())
                        .collect(),
                );
            }
        };
        let holds = |sections: &BTreeMap<DocumentId, BTreeSet<String>>| {
            sections
                .get(&document)
                .is_some_and(|names| names.contains(section))
        };
        if holds(&self.sections) {
            SectionResolution::Found(Target::Section {
                document,
                name: section.to_string(),
            })
        } else if holds(&self.dropped.sections) {
            SectionResolution::Unavailable
        } else {
            SectionResolution::NoSection(document)
        }
    }

    /// What `path` points to, written in a document of `scope`, among the targets `wanted` keeps:
    /// only among the globals' with `globals_only`.
    fn resolve_path(
        &self,
        scope: Option<&DocumentId>,
        globals_only: bool,
        path: &str,
        wanted: impl Fn(&Target) -> bool,
    ) -> Resolution {
        let admitted = |targets: &[Target]| -> Vec<Target> {
            targets
                .iter()
                .filter(|target| wanted(target))
                .cloned()
                .collect()
        };
        let named_in = |scope: &DocumentId| {
            let named = self.names.get(scope).and_then(|names| names.get(path));
            admitted(named.map_or(&[], Vec::as_slice))
        };
        if globals_only {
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
            .items
            .get(module)
            .is_some_and(|dropped| dropped.contains(within))
    }

    /// Whether the absolute `path`, resolving to nothing, names something the set leaves out:
    /// something dropped, a standard library module the set lacks, or any extension it lacks.
    fn is_unavailable(&self, path: &str) -> bool {
        if self.completeness == Completeness::Complete {
            return false;
        }
        let dropped = self.dropped.items.iter().any(|(module, dropped)| {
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

/// Whether `target` is a whole document, the only target a link to a section may name before its `#`.
fn is_document(target: &Target) -> bool {
    matches!(target, Target::Document { .. })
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
