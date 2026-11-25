//! A whole set of documentation, whose links resolve among its documents.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use frostlang::docs::DocsSource;
use frostlang::stdlib::StdlibConfig;
use frostlang::{Docs, Importer, Stdlib};

use crate::failure::{CheckError, Failure, Problem};
use crate::items::Items;
use crate::place::{Document, Location, Target};
use crate::walk::Contents;
use crate::{Block, Module, Page};

/// The documentation of a whole build of Frost: the globals, the pages about the language, and modules.
///
/// Assemble one [`from_importer`](Self::from_importer), for exactly what a host's configuration provides,
/// or as [`complete`](Self::complete) first-party documentation.
/// Either way, it holds the globals and the language pages from [`frostlang::docs`].
#[derive(Clone, Debug)]
pub struct DocSet {
    globals: Module,
    pages: Vec<Page>,
    modules: BTreeMap<String, Module>,
    origins: BTreeMap<Document, DocsSource>,
    // What a link may name within each document of the globals or a module.
    documented: BTreeMap<Document, BTreeSet<String>>,
    completeness: Completeness,
    // The entries dropped from each module, by import path.
    dropped: BTreeMap<String, BTreeSet<String>>,
}

/// Whether a set holds every module its links may point to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Completeness {
    /// Every module of a build: every link resolves.
    Complete,
    /// Some modules: links to the standard library modules and extensions it lacks are unavailable, left for a complete set.
    Partial,
}

/// What a Frost link resolves to, from [`DocSet::resolve`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// What it points to.
    Found(Target),
    /// Something a set assembled [`from_importer`](DocSet::from_importer) leaves out:
    /// an entry naming nothing the configuration provides, or a standard library module or extension it does not provide.
    /// Not a failure: a renderer shows the link's text without the link.
    Unavailable,
    /// Nothing.
    Broken,
    /// Several things, each of which it may point to.
    Ambiguous(Vec<Target>),
}

/// The documentation that Frost links point to: for each target, the places linking to it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct References(BTreeMap<Target, BTreeSet<Location>>);

impl References {
    /// The places linking to `target`, in order.
    pub fn referenced_by(&self, target: &Target) -> impl Iterator<Item = &Location> {
        self.0.get(target).into_iter().flatten()
    }

    /// Each target, in order, with the places linking to it.
    pub fn iter(&self) -> impl Iterator<Item = (&Target, &BTreeSet<Location>)> {
        self.0.iter()
    }

    fn add(&mut self, target: Target, source: Location) {
        self.0.entry(target).or_default().insert(source);
    }
}

/// A module's documentation to assemble: its import path and its `Docs`.
pub(crate) struct ModuleDocs<'a> {
    pub(crate) path: String,
    pub(crate) docs: &'a Docs,
    /// The module's items in the configuration the set documents, if it documents one.
    /// Entries naming none of them are dropped, and links to them are unavailable.
    pub(crate) items: Option<Items>,
}

impl DocSet {
    /// The documentation of `importer`'s configuration: each of its [`modules`](Importer::modules) that has documentation.
    /// An entry naming nothing the configuration provides is dropped, and links to it are [`Resolution::Unavailable`].
    pub fn from_importer(importer: &Importer) -> Result<Self, CheckError> {
        let modules = importer.modules().iter().filter_map(|module| {
            Some(ModuleDocs {
                path: module.path().to_string(),
                docs: module.docs()?,
                items: Some(Items::of_content(module.content())),
            })
        });
        Self::assemble(modules, Completeness::Partial)
    }

    /// The documentation of every standard library module, and of `extensions`, each mounted at `ext.<name>`:
    /// with the first-party extensions, all of Frost's own documentation.
    /// Every link in it must resolve: none is [`Resolution::Unavailable`].
    pub fn complete(extensions: &[Docs]) -> Result<Self, CheckError> {
        let stdlib = Stdlib::complete(StdlibConfig::default());
        let std = stdlib
            .modules()
            .iter()
            .filter_map(|module| Some((format!("std.{}", module.name()), module.docs()?)));
        let ext = extensions
            .iter()
            .map(|docs| (format!("ext.{}", docs.name()), docs));
        let modules = std.chain(ext).map(|(path, docs)| ModuleDocs {
            path,
            docs,
            items: None,
        });
        Self::assemble(modules, Completeness::Complete)
    }

    /// The set of the core's documentation and `modules`.
    pub(crate) fn assemble<'a>(
        modules: impl IntoIterator<Item = ModuleDocs<'a>>,
        completeness: Completeness,
    ) -> Result<Self, CheckError> {
        let mut reader = Reader::default();
        let globals = reader.read(
            Document::Globals,
            &frostlang::docs::globals(),
            Module::from_docs,
        );
        let pages: Vec<Page> = frostlang::docs::language()
            .iter()
            .filter_map(|docs| {
                let document = Document::Page {
                    name: docs.name().to_string(),
                };
                reader.read(document, docs, Page::from_docs)
            })
            .collect();
        let mut dropped = BTreeMap::new();
        let mut read_modules = BTreeMap::new();
        for ModuleDocs { path, docs, items } in modules {
            let document = Document::Module { path: path.clone() };
            let Some(mut module) = reader.read(document, docs, Module::from_docs) else {
                continue;
            };
            if let Some(items) = &items {
                let mut absent = BTreeSet::new();
                drop_entries(&mut module.body, items, None, &mut absent);
                dropped.insert(path.clone(), absent);
            }
            read_modules.insert(path, module);
        }
        let Reader { origins, failures } = reader;
        if !failures.is_empty() {
            return Err(CheckError(failures));
        }
        let globals = globals.expect("documentation that cannot be read leaves a failure");
        let documented = documented_names(&globals, &read_modules);
        Ok(Self {
            globals,
            pages,
            modules: read_modules,
            origins,
            documented,
            completeness,
            dropped,
        })
    }

    /// The globals' documentation.
    pub fn globals(&self) -> &Module {
        &self.globals
    }

    /// The pages about the language, in reading order.
    pub fn pages(&self) -> &[Page] {
        &self.pages
    }

    /// Each module's documentation, with the path a script imports it by, in path order.
    pub fn modules(&self) -> impl Iterator<Item = (&str, &Module)> {
        self.modules
            .iter()
            .map(|(path, module)| (path.as_str(), module))
    }

    /// Each document of the set: the globals, the pages, then the modules.
    pub(crate) fn documents(&self) -> impl Iterator<Item = Document> + '_ {
        let pages = self.pages.iter().map(|page| Document::Page {
            name: page.name.clone(),
        });
        let modules = self
            .modules
            .keys()
            .map(|path| Document::Module { path: path.clone() });
        std::iter::once(Document::Globals)
            .chain(pages)
            .chain(modules)
    }

    /// The contents of `document`, one of the set's.
    pub(crate) fn contents(&self, document: &Document) -> Contents<'_> {
        let (summary, body) = match document {
            Document::Globals => (&self.globals.summary, &self.globals.body),
            Document::Module { path } => {
                let module = &self.modules[path];
                (&module.summary, &module.body)
            }
            Document::Page { name } => {
                let page = self
                    .pages
                    .iter()
                    .find(|page| page.name == *name)
                    .expect("the document is one of the set's");
                (&page.summary, &page.body)
            }
        };
        Contents::of(summary, body)
    }

    /// Where the Markdown of `document`, one of the set's, came from.
    pub(crate) fn origin(&self, document: &Document) -> &DocsSource {
        &self.origins[document]
    }

    /// What the Frost link to `path`, written in `from`, points to.
    ///
    /// A path names, first, an entry or type of `from` itself, as `seed` or `rng.int`.
    /// Failing that, it names one of:
    /// a global, as `map`;
    /// a module, as `std.random`, or an entry or type within it, as `std.random.seed`;
    /// or a page about the language, as `lang.introduction`.
    pub fn resolve(&self, from: &Document, path: &str) -> Resolution {
        if self
            .documented
            .get(from)
            .is_some_and(|names| names.contains(path))
        {
            return Resolution::Found(Target::Item {
                document: from.clone(),
                path: path.to_string(),
            });
        }
        // Relative first even for an entry the configuration dropped: the link means that entry, not a namesake.
        if let Document::Module { path: module } = from
            && self.is_dropped(module, path)
        {
            return Resolution::Unavailable;
        }
        let mut targets = self.absolute_targets(path);
        match targets.len() {
            0 if self.is_unavailable(path) => Resolution::Unavailable,
            0 => Resolution::Broken,
            1 => Resolution::Found(targets.remove(0)),
            _ => Resolution::Ambiguous(targets),
        }
    }

    fn absolute_targets(&self, path: &str) -> Vec<Target> {
        let global = self.documented[&Document::Globals]
            .contains(path)
            .then(|| Target::Item {
                document: Document::Globals,
                path: path.to_string(),
            });
        let modules = self.modules.keys().filter_map(|module| {
            let document = Document::Module {
                path: module.clone(),
            };
            if path == module {
                return Some(Target::Document(document));
            }
            let within = path_within(module, path)?;
            self.documented[&document]
                .contains(within)
                .then(|| Target::Item {
                    document,
                    path: within.to_string(),
                })
        });
        let page = path.strip_prefix("lang.").and_then(|name| {
            self.pages.iter().any(|page| page.name == name).then(|| {
                Target::Document(Document::Page {
                    name: name.to_string(),
                })
            })
        });
        global.into_iter().chain(modules).chain(page).collect()
    }

    /// Whether the entry at `within` was dropped from the module at `module`.
    fn is_dropped(&self, module: &str, within: &str) -> bool {
        self.dropped
            .get(module)
            .is_some_and(|entries| entries.contains(within))
    }

    /// Whether the absolute `path`, resolving to nothing, names something the set leaves out:
    /// a dropped entry, a standard library module the set lacks, or any extension it lacks.
    fn is_unavailable(&self, path: &str) -> bool {
        if self.completeness == Completeness::Complete {
            return false;
        }
        let dropped = self.dropped.iter().any(|(module, entries)| {
            path_within(module, path).is_some_and(|within| entries.contains(within))
        });
        let mut segments = path.split('.');
        let lacked_module = match (segments.next(), segments.next()) {
            (Some("std"), Some(name)) => {
                std_module_names().contains(name)
                    && !self.modules.contains_key(&format!("std.{name}"))
            }
            (Some("ext"), Some(name)) => !self.modules.contains_key(&format!("ext.{name}")),
            _ => false,
        };
        dropped || lacked_module
    }

    /// Checks that every Frost link in the set resolves, giving every target with the places linking to it.
    pub fn check_links(&self) -> Result<References, CheckError> {
        let mut references = References::default();
        let failures: Vec<Failure> = self
            .documents()
            .flat_map(|document| self.link_failures(&document, &mut references))
            .collect();
        CheckError::unless_any(failures).map(|()| references)
    }

    /// Resolves each link of `document`, adding what it finds to `references`
    /// and giving a failure for each link that fails to resolve.
    pub(crate) fn link_failures(
        &self,
        document: &Document,
        references: &mut References,
    ) -> Vec<Failure> {
        let origin = self.origin(document);
        self.contents(document)
            .links
            .iter()
            .filter_map(|link| {
                let location = Location {
                    document: document.clone(),
                    item: link.item.map(str::to_string),
                };
                let path = link.path.to_string();
                let problem = match self.resolve(document, link.path) {
                    Resolution::Found(target) => {
                        references.add(target, location);
                        return None;
                    }
                    Resolution::Unavailable => return None,
                    Resolution::Broken => Problem::BrokenLink { path },
                    Resolution::Ambiguous(targets) => Problem::AmbiguousLink { path, targets },
                };
                Some(Failure {
                    origin: origin.clone(),
                    location,
                    problem,
                })
            })
            .collect()
    }
}

/// The part of `path` within the module at `module`, as `seed` of `std.random.seed`, if it is within it.
fn path_within<'p>(module: &str, path: &'p str) -> Option<&'p str> {
    path.strip_prefix(module)?.strip_prefix('.')
}

/// What a link may name within the globals and within each module: every entry's path and every type's name.
fn documented_names(
    globals: &Module,
    modules: &BTreeMap<String, Module>,
) -> BTreeMap<Document, BTreeSet<String>> {
    let modules = modules
        .iter()
        .map(|(path, module)| (Document::Module { path: path.clone() }, module));
    std::iter::once((Document::Globals, globals))
        .chain(modules)
        .map(|(document, module)| {
            let contents = Contents::of(&module.summary, &module.body);
            (
                document,
                contents.documented().map(str::to_string).collect(),
            )
        })
        .collect()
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

/// Reads documents, noting where each came from and each that cannot be read.
#[derive(Default)]
struct Reader {
    origins: BTreeMap<Document, DocsSource>,
    failures: Vec<Failure>,
}

impl Reader {
    fn read<T>(
        &mut self,
        document: Document,
        docs: &Docs,
        read: impl FnOnce(&Docs) -> Result<T, crate::IngestError>,
    ) -> Option<T> {
        self.origins.insert(document.clone(), docs.source().clone());
        read(docs)
            .map_err(|error| self.failures.push(unreadable(document, docs, error)))
            .ok()
    }
}

/// The failure of `docs`, documenting `document`, to be read.
fn unreadable(document: Document, docs: &Docs, error: crate::IngestError) -> Failure {
    Failure {
        origin: docs.source().clone(),
        location: Location {
            document,
            item: None,
        },
        problem: Problem::Unreadable(error),
    }
}

/// Drops from `blocks` the entries naming none of `module_items`, adding their paths to `dropped`.
/// `member_of` is the type enclosing `blocks`, if any.
fn drop_entries(
    blocks: &mut Vec<Block>,
    module_items: &Items,
    member_of: Option<&str>,
    dropped: &mut BTreeSet<String>,
) {
    blocks.retain_mut(|block| match block {
        Block::Entry { path, .. } if module_items.names_nothing(path, member_of) => {
            dropped.insert(path.clone());
            false
        }
        Block::Type { name, body, .. } => {
            drop_entries(body, module_items, Some(name), dropped);
            true
        }
        Block::Section { content, .. } => {
            drop_entries(content, module_items, member_of, dropped);
            true
        }
        Block::List { items, .. } => {
            for item in items {
                drop_entries(item, module_items, member_of, dropped);
            }
            true
        }
        _ => true,
    });
}
