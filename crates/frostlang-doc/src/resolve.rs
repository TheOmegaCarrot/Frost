//! Resolving the Frost links of a set's documents among those documents.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use frostlang::Stdlib;
use frostlang::stdlib::StdlibConfig;

use crate::docset::References;
use crate::documents::{Documents, module_id, scope_of};
use crate::failure::{Candidate, DocError, Failure, Problem};
use crate::place::{DocumentId, Target};
use crate::read_documents::Origins;
use crate::walk::{Contents, FoundItem, visit_links_mut};
use crate::{Disambiguator, Link};

#[cfg(test)]
mod admits_tests;

/// Gives each Frost link of `documents` its target, and returns what links to each target,
/// failing where any link resolves to nothing or to several things (see [`DocSet::build`](crate::DocSet::build)).
/// `origins` holds where each document's Markdown came from.
pub(crate) fn resolve_links(
    documents: &mut Documents,
    origins: &Origins,
) -> Result<References, DocError> {
    let resolver = Resolver::new(documents);
    let mut references = References::default();
    let mut failures = Vec::new();
    for (document, content) in documents.iter_mut() {
        visit_links_mut(content, |item, link| {
            let (target, resolved) = match link {
                Link::Url { .. } => return,
                Link::Frost {
                    path,
                    disambiguator,
                    target,
                } => (target, resolver.path_target(document, *disambiguator, path)),
                Link::Section {
                    path,
                    section,
                    target,
                } => (target, resolver.section_target(document, path, section)),
            };
            match resolved {
                Ok(found) => {
                    if let Some(found) = &found {
                        references.add(found.clone(), referrer(document, item));
                    }
                    *target = found;
                }
                Err(problem) => {
                    let origin = &origins[document];
                    let item = item.map(FoundItem::name);
                    failures.push(Failure::at(origin, document.clone(), item, problem));
                }
            }
        });
    }
    DocError::unless_any(failures)?;
    Ok(references)
}

/// What refers to the target of a link in `document`: `item`, the innermost entry or type holding the link, or else the document.
fn referrer(document: &DocumentId, item: Option<FoundItem>) -> Target {
    let document = document.clone();
    match item {
        None => Target::Document { document },
        Some(FoundItem::Entry(path)) => Target::Entry {
            document,
            path: path.to_string(),
        },
        Some(FoundItem::Type(name)) => Target::Type {
            document,
            name: name.to_string(),
        },
    }
}

/// What a path resolves to.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Resolution {
    /// What it points to.
    Found(Target),
    /// Something in a standard library module that exists, but whose documentation the set lacks (see [`Link`]).
    Unavailable,
    /// Nothing.
    Broken,
    /// Several things, each of which it may point to.
    Ambiguous(Vec<Target>),
}

/// What Frost links resolve to among the documents of a set.
struct Resolver {
    // What a link may name relative to the globals, or to a module, keyed by scope (see `scope_of`):
    // each name with what it names, wherever among the module's documents that is:
    // at most one item (an entry or a namespace's document) and one type.
    names: BTreeMap<DocumentId, BTreeMap<String, Vec<Target>>>,
    // Every document that is no module's, by its path: the globals' and every page.
    // Their paths are distinct: no page is `lang.globals`, as the core alone supplies the reference's pages, and names none so.
    outside_modules: BTreeMap<String, DocumentId>,
    // The name of every section of each document.
    sections: BTreeMap<DocumentId, BTreeSet<String>>,
}

impl Resolver {
    /// What links resolve to among `documents`.
    fn new(documents: &Documents) -> Self {
        let outside_modules = documents
            .iter()
            .filter(|(document, _)| document.module().is_none())
            .map(|(document, _)| (document.path(), document.clone()))
            .collect();
        let sections = documents
            .iter()
            .map(|(document, content)| {
                let names = Contents::of(content).sections;
                let names = names.into_iter().map(str::to_string).collect();
                (document.clone(), names)
            })
            .collect();
        Self {
            names: link_names(documents),
            outside_modules,
            sections,
        }
    }

    /// The target of the link to `path` with `disambiguator`, written in `from`: `None` where unavailable.
    fn path_target(
        &self,
        from: &DocumentId,
        disambiguator: Option<Disambiguator>,
        path: &str,
    ) -> Result<Option<Target>, Problem> {
        match self.resolve(from, disambiguator, path) {
            Resolution::Found(target) => Ok(Some(target)),
            Resolution::Unavailable => Ok(None),
            Resolution::Broken => Err(Problem::BrokenLink {
                path: path.to_string(),
                disambiguator,
            }),
            Resolution::Ambiguous(targets) => Err(Problem::AmbiguousLink {
                path: path.to_string(),
                disambiguator,
                candidates: self.candidates(from, path, targets),
            }),
        }
    }

    /// The target of the link to the section named `section` of the document at `path`, written in `from`:
    /// `None` where unavailable.
    fn section_target(
        &self,
        from: &DocumentId,
        path: &str,
        section: &str,
    ) -> Result<Option<Target>, Problem> {
        // Each target kept is a document, which `Target::document` gives.
        let document = match self.resolve_path(from, false, path, is_document) {
            Resolution::Found(target) => target.document().clone(),
            Resolution::Unavailable => return Ok(None),
            Resolution::Broken => {
                return Err(Problem::BrokenSectionLink {
                    path: path.to_string(),
                    section: section.to_string(),
                });
            }
            // Two documents never share a path: a page's, or the globals', begins with a family's prefix, which no host component may be named;
            // a module is given once and its name holds no `.`, so no namespace's path is another module's;
            // and a namespace's document is given once.
            Resolution::Ambiguous(_) => {
                unreachable!("building a set rejects two documents sharing a path")
            }
        };
        let holds_section = self
            .sections
            .get(&document)
            .is_some_and(|names| names.contains(section));
        if holds_section {
            Ok(Some(Target::Section {
                document,
                name: section.to_string(),
            }))
        } else {
            Err(Problem::UnknownSection {
                path: path.to_string(),
                section: section.to_string(),
                document,
            })
        }
    }

    /// What `path` with `disambiguator`, written in `from`, points to
    /// (see [What a Frost link names](crate#what-a-frost-link-names)).
    fn resolve(
        &self,
        from: &DocumentId,
        disambiguator: Option<Disambiguator>,
        path: &str,
    ) -> Resolution {
        let globals_only = disambiguator == Some(Disambiguator::Global);
        self.resolve_path(from, globals_only, path, |target| {
            admits(disambiguator, target)
        })
    }

    /// What `path`, written in `from`, points to, among the targets `wanted` keeps:
    /// only among the globals' with `globals_only`.
    fn resolve_path(
        &self,
        from: &DocumentId,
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
        if let Some(resolution) = scope_of(from).and_then(|scope| found(named_in(&scope))) {
            return resolution;
        }
        found(admitted(&self.absolute_targets(path))).unwrap_or_else(|| {
            if self.is_in_lacked_std_module(path) {
                Resolution::Unavailable
            } else {
                Resolution::Broken
            }
        })
    }

    /// `targets`, which a link to `path` written in `from` may point to, each with the disambiguators reaching it alone.
    fn candidates(&self, from: &DocumentId, path: &str, targets: Vec<Target>) -> Vec<Candidate> {
        targets
            .into_iter()
            .map(|target| {
                let reached = Resolution::Found(target.clone());
                let disambiguators = Disambiguator::ALL
                    .into_iter()
                    .filter(|&disambiguator| {
                        self.resolve(from, Some(disambiguator), path) == reached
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
        let outside_modules = self
            .outside_modules
            .get(path)
            .map(|document| Target::Document {
                document: document.clone(),
            });
        global.chain(modules).chain(outside_modules).collect()
    }

    /// Whether the absolute `path`, resolving to nothing, is within a standard library module that exists
    /// but whose documentation the set lacks.
    fn is_in_lacked_std_module(&self, path: &str) -> bool {
        let mut segments = path.split('.');
        match (segments.next(), segments.next()) {
            (Some("std"), Some(name)) => {
                std_module_names().contains(name) && !self.has_module(&format!("std.{name}"))
            }
            _ => false,
        }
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

/// What a link may name relative to the globals and to each module of `documents`, keyed by scope (see [`scope_of`]):
/// every entry's path and every type's name, with the document holding it, and every namespace with a document of its own.
fn link_names(documents: &Documents) -> BTreeMap<DocumentId, BTreeMap<String, Vec<Target>>> {
    let mut names: BTreeMap<DocumentId, BTreeMap<String, Vec<Target>>> = BTreeMap::new();
    for (document, content) in documents.iter() {
        let Some(scope) = scope_of(document) else {
            continue;
        };
        let in_scope = names.entry(scope).or_default();
        let mut add = |name: &str, target| {
            in_scope.entry(name.to_string()).or_default().push(target);
        };
        let contents = Contents::of(content);
        for entry in contents.entries {
            let target = Target::Entry {
                document: document.clone(),
                path: entry.path.to_string(),
            };
            add(entry.path, target);
        }
        for name in contents.types {
            let target = Target::Type {
                document: document.clone(),
                name: name.to_string(),
            };
            add(name, target);
        }
        if let DocumentId::Namespace { namespace, .. } = document {
            let target = Target::Document {
                document: document.clone(),
            };
            add(namespace, target);
        }
    }
    names
}

/// The name of every standard library module, as `math` for `std.math`, known whether or not a set has its documentation:
/// so a link into one the set lacks is unavailable, and a link to one that does not exist is broken in any set.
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
