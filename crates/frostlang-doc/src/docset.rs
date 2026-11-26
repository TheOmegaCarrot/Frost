//! A whole set of documentation, whose links resolve among its documents.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use frostlang::docs::DocsSource;
use frostlang::stdlib::StdlibConfig;
use frostlang::{Docs, Importer, Stdlib, is_identifier_like_and_not_keyword};

use crate::failure::{Candidate, CheckError, Failure, Problem};
use crate::items::Items;
use crate::place::{Document, Location, Target};
use crate::walk::Contents;
use crate::{Block, Disambiguator, Inline, Module, Page};

#[cfg(test)]
mod admits_tests;

/// The path prefix of the introduction's pages, as `intro.welcome`.
const INTRODUCTION: &str = "intro";

/// The path prefix of the language reference's pages, as `lang.overview`.
const LANGUAGE: &str = "lang";

/// The documentation of a whole build of Frost: the globals, the pages about the language, and modules.
///
/// Assemble one [`from_importer`](Self::from_importer), for exactly what a host's configuration provides,
/// or as [`complete`](Self::complete) first-party documentation.
/// Either way, it holds the globals and the pages about the language from [`frostlang::docs`].
#[derive(Clone, Debug)]
pub struct DocSet {
    globals: Module,
    introduction: Vec<Page>,
    language: Vec<Page>,
    modules: BTreeMap<String, DocumentedModule>,
    origins: BTreeMap<Document, DocsSource>,
    // What a link may name relative to the globals, or to a module, keyed by the globals' document or the module's own:
    // each name with what it names, wherever among the module's documents that is:
    // at most one item (an entry or a namespace's document) and one type.
    names: BTreeMap<Document, BTreeMap<String, Vec<Target>>>,
    completeness: Completeness,
    // What was dropped from each module, by import path: the paths of entries and types, and the namespaces whose documents were dropped.
    dropped: BTreeMap<String, BTreeSet<String>>,
}

/// The documentation of one module: its own document, and those of its namespaces documented in documents of their own.
#[derive(Clone, Debug)]
pub struct DocumentedModule {
    own: Module,
    namespaces: BTreeMap<String, Module>,
}

impl DocumentedModule {
    /// The module's own document.
    pub fn own(&self) -> &Module {
        &self.own
    }

    /// The documents of the module's namespaces, each with the namespace's path within the module, in path order.
    pub fn namespaces(&self) -> impl Iterator<Item = (&str, &Module)> {
        self.namespaces
            .iter()
            .map(|(namespace, module)| (namespace.as_str(), module))
    }

    /// Each document of the module at `path`, with its identity: its own, then its namespaces'.
    fn documents<'a>(&'a self, path: &'a str) -> impl Iterator<Item = (Document, &'a Module)> {
        let own = std::iter::once((
            Document::Module {
                path: path.to_string(),
            },
            &self.own,
        ));
        let namespaces = self.namespaces.iter().map(move |(namespace, module)| {
            let document = Document::Namespace {
                module: path.to_string(),
                namespace: namespace.clone(),
            };
            (document, module)
        });
        own.chain(namespaces)
    }

    /// The namespace whose document `path` belongs in: the innermost holding it that has one, or `None` for the module's own.
    fn namespace_holding(&self, path: &str) -> Option<&str> {
        self.namespaces
            .keys()
            .filter(|namespace| path_within(namespace, path).is_some())
            .max_by_key(|namespace| namespace.len())
            .map(String::as_str)
    }

    /// Drops what `items` lacks: the documents of absent namespaces, and the entries naming nothing.
    /// Gives the paths of the entries and types dropped, and the namespaces whose documents were.
    fn drop_absent(&mut self, items: &Items) -> BTreeSet<String> {
        let mut dropped = BTreeSet::new();
        self.namespaces.retain(|namespace, module| {
            if items.has_namespace(namespace) {
                return true;
            }
            let contents = Contents::of(&module.summary, &module.body);
            dropped.extend(contents.documented().map(str::to_string));
            dropped.insert(namespace.clone());
            false
        });
        for module in std::iter::once(&mut self.own).chain(self.namespaces.values_mut()) {
            drop_entries(&mut module.body, items, None, &mut dropped);
        }
        dropped
    }
}

/// The content of one document of a [`DocSet`], whether a module's or a page about the language.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DocumentContent<'a> {
    /// The title, from the document's single top-level heading.
    pub title: &'a str,
    /// The paragraph after the title.
    pub summary: &'a [Inline],
    /// Everything after the summary, in the order written.
    pub body: &'a [Block],
}

impl<'a> DocumentContent<'a> {
    fn of_module(module: &'a Module) -> Self {
        Self {
            title: &module.title,
            summary: &module.summary,
            body: &module.body,
        }
    }

    fn of_page(page: &'a Page) -> Self {
        Self {
            title: &page.title,
            summary: &page.summary,
            body: &page.body,
        }
    }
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
    /// an entry naming nothing the configuration provides, a namespace it lacks,
    /// or a standard library module or extension it does not provide.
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

/// A module's documentation to assemble: its import path and its `Docs`, its own first.
pub(crate) struct ModuleToAssemble<'a> {
    pub(crate) path: String,
    pub(crate) docs: &'a [Docs],
    /// The module's items in the configuration the set documents, if it documents one.
    /// What names none of them is dropped, and links to it are unavailable.
    pub(crate) items: Option<Items>,
}

impl DocSet {
    /// The documentation of `importer`'s configuration: each of its [`modules`](Importer::modules) that has documentation.
    /// The document of a namespace the configuration lacks, and an entry naming nothing it provides, are dropped,
    /// and links to them are [`Resolution::Unavailable`].
    pub fn from_importer(importer: &Importer) -> Result<Self, CheckError> {
        let modules = importer
            .modules()
            .iter()
            .filter(|module| !module.docs().is_empty())
            .map(|module| ModuleToAssemble {
                path: module.path().to_string(),
                docs: module.docs(),
                items: Some(Items::of_content(module.content())),
            });
        Self::assemble(modules, Completeness::Partial)
    }

    /// The documentation of every standard library module, and of `extensions`, each mounted at `ext.<name>`, its own document's name:
    /// with the first-party extensions, all of Frost's own documentation.
    /// Every link in it must resolve: none is [`Resolution::Unavailable`].
    pub fn complete(extensions: &[Vec<Docs>]) -> Result<Self, CheckError> {
        let stdlib = Stdlib::complete(StdlibConfig::default());
        let std = stdlib.modules().iter().map(|module| ModuleToAssemble {
            path: format!("std.{}", module.name()),
            docs: module.docs(),
            items: None,
        });
        let ext = extensions.iter().map(|docs| ModuleToAssemble {
            path: format!("ext.{}", docs.first().map_or("", |own| own.name())),
            docs,
            items: None,
        });
        let modules = std.chain(ext).filter(|module| !module.docs.is_empty());
        Self::assemble(modules, Completeness::Complete)
    }

    /// The set of the core's documentation and `modules`, each of which has at least its own document.
    pub(crate) fn assemble<'a>(
        modules: impl IntoIterator<Item = ModuleToAssemble<'a>>,
        completeness: Completeness,
    ) -> Result<Self, CheckError> {
        let mut reader = Reader::default();
        let globals = reader.read(
            Document::Globals,
            &frostlang::docs::globals(),
            Module::from_docs,
        );
        let introduction = reader.read_pages(INTRODUCTION, frostlang::docs::introduction());
        let language = reader.read_pages(LANGUAGE, frostlang::docs::language());
        let mut dropped = BTreeMap::new();
        let mut read_modules = BTreeMap::new();
        for ModuleToAssemble { path, docs, items } in modules {
            let Some(mut module) = reader.read_module(&path, docs) else {
                continue;
            };
            if let Some(items) = &items {
                dropped.insert(path.clone(), module.drop_absent(items));
            }
            read_modules.insert(path, module);
        }
        let Reader { origins, failures } = reader;
        if !failures.is_empty() {
            return Err(CheckError(failures));
        }
        let globals = globals.expect("documentation that cannot be read leaves a failure");
        let names = link_names(&globals, &read_modules);
        Ok(Self {
            globals,
            introduction,
            language,
            modules: read_modules,
            origins,
            names,
            completeness,
            dropped,
        })
    }

    /// The globals' documentation.
    pub fn globals(&self) -> &Module {
        &self.globals
    }

    /// The pages of the introduction to the language, in reading order, linked to as `intro.<name>`.
    pub fn introduction(&self) -> &[Page] {
        &self.introduction
    }

    /// The pages of the language's reference, in reading order, linked to as `lang.<name>`.
    pub fn language(&self) -> &[Page] {
        &self.language
    }

    /// Each module's documentation, with the path a script imports it by, in path order.
    pub fn modules(&self) -> impl Iterator<Item = (&str, &DocumentedModule)> {
        self.modules
            .iter()
            .map(|(path, module)| (path.as_str(), module))
    }

    /// The pages about the language, each with its path.
    fn pages(&self) -> impl Iterator<Item = (String, &Page)> {
        let introduction = self
            .introduction
            .iter()
            .map(|page| (format!("{INTRODUCTION}.{}", page.name), page));
        let language = self
            .language
            .iter()
            .map(|page| (format!("{LANGUAGE}.{}", page.name), page));
        introduction.chain(language)
    }

    /// Each document of the set with its content:
    /// the globals; the introduction's pages, then the reference's, in reading order;
    /// then each module, in path order, its own document followed by its namespaces' in path order.
    pub fn documents(&self) -> impl Iterator<Item = (Document, DocumentContent<'_>)> {
        let globals =
            std::iter::once((Document::Globals, DocumentContent::of_module(&self.globals)));
        let pages = self
            .pages()
            .map(|(path, page)| (Document::Page { path }, DocumentContent::of_page(page)));
        let modules = self.modules.iter().flat_map(|(path, module)| {
            module
                .documents(path)
                .map(|(document, documented)| (document, DocumentContent::of_module(documented)))
        });
        globals.chain(pages).chain(modules)
    }

    /// The content of `document`, if it is one of the set's.
    pub fn content(&self, document: &Document) -> Option<DocumentContent<'_>> {
        match document {
            Document::Globals => Some(DocumentContent::of_module(&self.globals)),
            Document::Module { path } => {
                Some(DocumentContent::of_module(&self.modules.get(path)?.own))
            }
            Document::Namespace { module, namespace } => {
                let documented = self.modules.get(module)?.namespaces.get(namespace)?;
                Some(DocumentContent::of_module(documented))
            }
            Document::Page { path } => self
                .pages()
                .find(|(page_path, _)| page_path == path)
                .map(|(_, page)| DocumentContent::of_page(page)),
        }
    }

    /// The documents of `scope`, the globals' document or a module's own: the globals', or each of the module's.
    pub(crate) fn documents_of(&self, scope: &Document) -> Vec<Document> {
        match scope {
            Document::Module { path } => self.modules[path]
                .documents(path)
                .map(|(document, _)| document)
                .collect(),
            _ => vec![scope.clone()],
        }
    }

    /// The entries, types, examples, and links of `document`, one of the set's, each with where it sits.
    pub(crate) fn walk(&self, document: &Document) -> Contents<'_> {
        let content = self
            .content(document)
            .expect("the document is one of the set's");
        Contents::of(content.summary, content.body)
    }

    /// Where the Markdown of `document`, one of the set's, came from.
    pub(crate) fn origin(&self, document: &Document) -> &DocsSource {
        &self.origins[document]
    }

    /// What the Frost link to `path`, written in `from`, points to.
    ///
    /// A path names, first, something documented in the module `from` documents, or in the globals for the globals' document:
    /// an entry or type, as `seed` or `rng.int`, or a namespace with a document of its own, as `json`.
    /// Failing that, it names one of:
    /// a global, as `map`;
    /// a module, as `std.random`, or something documented within it, as `std.random.seed`;
    /// or a page about the language, as `intro.welcome` or `lang.overview`.
    ///
    /// A path naming several things at the first of those steps that finds any is [`Resolution::Ambiguous`],
    /// as an entry and a type of one name in a module are.
    /// A [`Disambiguator`] beginning the path keeps, at each step, only what it admits:
    /// `type@` types, and `item@` everything else, so the first step finding any of those decides;
    /// `global@` looks among the globals alone, ahead of the module's own names, as `global@map`.
    /// A path whose `@` follows no disambiguator is [`Resolution::Broken`].
    ///
    /// This takes a path as written; for a link read into a [`LinkTarget::Frost`](crate::LinkTarget::Frost),
    /// [`resolve_link`](Self::resolve_link) takes its parts.
    pub fn resolve(&self, from: &Document, path: &str) -> Resolution {
        match Disambiguator::split(path) {
            Ok((disambiguator, path)) => self.resolve_link(from, disambiguator, path),
            Err(_) => Resolution::Broken,
        }
    }

    /// What the Frost link to `path` with `disambiguator`, written in `from`, points to,
    /// as [`resolve`](Self::resolve) gives for the path written with the disambiguator.
    pub fn resolve_link(
        &self,
        from: &Document,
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
        let named_in = |scope: &Document| {
            let named = self.names.get(scope).and_then(|names| names.get(path));
            admitted(named.map_or(&[], Vec::as_slice))
        };
        if disambiguator == Some(Disambiguator::Global) {
            return found(named_in(&Document::Globals)).unwrap_or(Resolution::Broken);
        }
        if let Some(resolution) = scope_of(from).and_then(|scope| found(named_in(&scope))) {
            return resolution;
        }
        // Relative first even for what the configuration dropped: the link means that, not a namesake.
        if let Some(module) = from.module()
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
    fn candidates(&self, from: &Document, path: &str, targets: Vec<Target>) -> Vec<Candidate> {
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

    fn absolute_targets(&self, path: &str) -> Vec<Target> {
        let global = self.names[&Document::Globals]
            .get(path)
            .into_iter()
            .flatten()
            .cloned();
        let modules = self.modules.keys().flat_map(|module| {
            let own = Document::Module {
                path: module.clone(),
            };
            if path == module {
                return vec![Target::Document(own)];
            }
            path_within(module, path)
                .and_then(|within| self.names[&own].get(within))
                .cloned()
                .unwrap_or_default()
        });
        let page = self
            .pages()
            .find(|(page_path, _)| page_path == path)
            .map(|(path, _)| Target::Document(Document::Page { path }));
        global.into_iter().chain(modules).chain(page).collect()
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
            .flat_map(|(document, _)| self.link_failures(&document, &mut references))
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
        self.walk(document)
            .links
            .iter()
            .filter_map(|link| {
                let location = Location {
                    document: document.clone(),
                    item: link.item.map(str::to_string),
                };
                let problem = match self.resolve_link(document, link.disambiguator, link.path) {
                    Resolution::Found(target) => {
                        references.add(target, location);
                        return None;
                    }
                    Resolution::Unavailable => return None,
                    Resolution::Broken => Problem::BrokenLink {
                        path: link.path.to_string(),
                        disambiguator: link.disambiguator,
                    },
                    Resolution::Ambiguous(targets) => Problem::AmbiguousLink {
                        path: link.path.to_string(),
                        disambiguator: link.disambiguator,
                        candidates: self.candidates(document, link.path, targets),
                    },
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

/// The globals' document, or the module's own document, that links from `document` resolve relative to, if any.
fn scope_of(document: &Document) -> Option<Document> {
    match document {
        Document::Globals => Some(Document::Globals),
        Document::Module { path } | Document::Namespace { module: path, .. } => {
            Some(Document::Module { path: path.clone() })
        }
        Document::Page { .. } => None,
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
                document: Document::Globals,
                ..
            } | Target::Type {
                document: Document::Globals,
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
fn path_within<'p>(prefix: &str, path: &'p str) -> Option<&'p str> {
    path.strip_prefix(prefix)?.strip_prefix('.')
}

/// What a link may name relative to the globals and to each module, keyed by the globals' document or the module's own:
/// every entry's path and every type's name, with the document holding it, and every namespace with a document of its own.
fn link_names(
    globals: &Module,
    modules: &BTreeMap<String, DocumentedModule>,
) -> BTreeMap<Document, BTreeMap<String, Vec<Target>>> {
    let items_of = |document: Document, module: &Module| {
        let contents = Contents::of(&module.summary, &module.body);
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
        Document::Globals,
        by_name(items_of(Document::Globals, globals)),
    );
    let modules = modules.iter().map(|(path, module)| {
        let items = module
            .documents(path)
            .flat_map(|(document, documented)| items_of(document, documented));
        let namespaces = module.namespaces().map(|(namespace, _)| {
            let document = Document::Namespace {
                module: path.clone(),
                namespace: namespace.to_string(),
            };
            (namespace.to_string(), Target::Document(document))
        });
        let own = Document::Module { path: path.clone() };
        (own, by_name(items.chain(namespaces)))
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

/// Reads documents, noting where each came from and each failure to read one.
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
            .map_err(|error| self.fail(docs.source(), document, None, Problem::Unreadable(error)))
            .ok()
    }

    /// Notes `problem` at `item`, if any, in `document`, whose Markdown came from `origin`.
    fn fail(
        &mut self,
        origin: &DocsSource,
        document: Document,
        item: Option<&str>,
        problem: Problem,
    ) {
        self.failures.push(Failure {
            origin: origin.clone(),
            location: Location {
                document,
                item: item.map(str::to_string),
            },
            problem,
        });
    }

    /// Reads the pages of `pages`, whose paths begin with `prefix`.
    fn read_pages(&mut self, prefix: &str, pages: &[Docs]) -> Vec<Page> {
        pages
            .iter()
            .filter_map(|docs| {
                let document = Document::Page {
                    path: format!("{prefix}.{}", docs.name()),
                };
                self.read(document, docs, Page::from_docs)
            })
            .collect()
    }

    /// Reads `docs`, the documentation of the module at `path`, its own document first,
    /// noting what breaks the rules for a module's documents.
    fn read_module(&mut self, path: &str, docs: &[Docs]) -> Option<DocumentedModule> {
        let (own_docs, namespace_docs) = docs.split_first()?;
        let own_document = Document::Module {
            path: path.to_string(),
        };
        // A module's name holds no `.`; a namespace document's does, so a first document with one is out of order.
        if own_docs.name().contains('.') {
            let problem = Problem::OwnDocumentNotFirst;
            self.fail(own_docs.source(), own_document, None, problem);
            return None;
        }
        let own = self.read(own_document.clone(), own_docs, Module::from_docs);
        let mut namespaces = BTreeMap::new();
        let mut namespaces_seen = BTreeSet::new();
        for docs in namespace_docs {
            let namespace = path_within(own_docs.name(), docs.name())
                .filter(|namespace| namespace.split('.').all(is_identifier_like_and_not_keyword));
            let Some(namespace) = namespace else {
                let module = own_docs.name().to_string();
                let problem = Problem::MisnamedDocument { module };
                self.fail(docs.source(), own_document.clone(), None, problem);
                continue;
            };
            let document = Document::Namespace {
                module: path.to_string(),
                namespace: namespace.to_string(),
            };
            // Only the first document of a namespace is read, so its origin is the one recorded.
            if !namespaces_seen.insert(namespace) {
                self.fail(docs.source(), document, None, Problem::DuplicateDocument);
                continue;
            }
            if let Some(read) = self.read(document, docs, Module::from_docs) {
                namespaces.insert(namespace.to_string(), read);
            }
        }
        let module = DocumentedModule {
            own: own?,
            namespaces,
        };
        self.check_arrangement(path, &module);
        Some(module)
    }

    /// Notes each entry of `module`, at `path`, in the wrong one of its documents (other than a type's member),
    /// each entry for a namespace with a document of its own, and each entry or type documented in more than one of them.
    fn check_arrangement(&mut self, path: &str, module: &DocumentedModule) {
        let mut entries_seen = BTreeSet::new();
        let mut types_seen = BTreeSet::new();
        for (document, documented) in module.documents(path) {
            let namespace = match &document {
                Document::Namespace { namespace, .. } => Some(namespace.as_str()),
                _ => None,
            };
            let origin = self.origins[&document].clone();
            let contents = Contents::of(&documented.summary, &documented.body);
            let mut types_documented_twice = BTreeSet::new();
            for type_name in &contents.types {
                if !types_seen.insert(*type_name) {
                    types_documented_twice.insert(*type_name);
                    let problem = Problem::DocumentedTwice;
                    self.fail(&origin, document.clone(), Some(type_name), problem);
                }
            }
            for entry in &contents.entries {
                // A type documented twice is reported once, not again for each of its members.
                if entry
                    .member_of
                    .is_some_and(|type_name| types_documented_twice.contains(type_name))
                {
                    continue;
                }
                // A type's members go wherever the type is: a type may be documented in any one of the documents.
                let belongs_in = module.namespace_holding(entry.path);
                let misplaced = entry.member_of.is_none() && belongs_in != namespace;
                // At most one problem per entry, so only an entry in its place counts toward documenting its path twice.
                let problem = if module.namespaces.contains_key(entry.path) {
                    // A link to the namespace could otherwise name both its document and this entry.
                    Problem::EntryForDocumentedNamespace
                } else if misplaced {
                    Problem::MisplacedEntry {
                        belongs_in: belongs_in.map(str::to_string),
                    }
                } else if !entries_seen.insert(entry.path) {
                    // A type's member may repeat an entry of another document, and a link to the path could then name both.
                    Problem::DocumentedTwice
                } else {
                    continue;
                };
                self.fail(&origin, document.clone(), Some(entry.path), problem);
            }
        }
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
