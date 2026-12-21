//! Assembling documentation into a set whose links are not yet checked: the stage before a [`DocSet`](crate::DocSet).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use frostlang::docs::MarkdownOrigin;
use frostlang::{MarkdownSource, is_identifier_like, is_identifier_like_and_not_keyword};

use crate::documents::{
    Completeness, DocumentedModule, Documents, module_id, namespace_id, page_id,
};
use crate::failure::{DocError, Failure, Problem};
use crate::items::Items;
use crate::place::{DocumentId, PageFamily, Target};
use crate::resolve::{Dropped, Resolution, Resolver, SectionResolution, path_within, scope_of};
use crate::walk::{Contents, FoundItem, FrostLink};
use crate::{Block, Disambiguator, Document, LinkTarget};

#[cfg(test)]
mod page_names_tests;

/// A module's documentation to assemble: its import path and its `MarkdownSource`s, its own first.
pub(crate) struct ModuleToAssemble<'a> {
    pub(crate) path: String,
    pub(crate) docs: &'a [MarkdownSource],
    /// The module's items, where the set is built from the live module.
    /// A partial set drops what names none of them (see [`Resolution::Unavailable`]).
    pub(crate) items: Option<Items>,
}

/// The documentation of a set, read and arranged, its links not yet checked.
pub(crate) struct Assembly {
    pub(crate) documents: Documents<LinkTarget>,
    origins: BTreeMap<DocumentId, MarkdownOrigin>,
    pub(crate) resolver: Resolver,
    // What is known of the items the globals' entries, and a live module's, document,
    // keyed by the globals' document or the module's own.
    items: BTreeMap<DocumentId, Items>,
}

/// What the links of one document of an assembly point to.
pub(crate) struct DocumentLinks {
    /// A failure for each link resolving to nothing or to several things.
    pub(crate) failures: Vec<Failure>,
    /// Each link that resolves, by what it points to and what holds it (see [`References`](crate::References)).
    pub(crate) references: Vec<(Target, Target)>,
    /// What each link not failing points to.
    pub(crate) targets: LinkTable,
}

/// What the Frost links of a document point to, each link by its target as written: `None` where unavailable.
pub(crate) type LinkTable = HashMap<LinkTarget, Option<Target>>;

impl Assembly {
    /// The assembly of the core's documentation, the host's pages `host_pages`, and `modules`,
    /// each of which has at least its own document.
    pub(crate) fn new<'a>(
        modules: impl IntoIterator<Item = ModuleToAssemble<'a>>,
        host_pages: &[MarkdownSource],
        completeness: Completeness,
    ) -> Result<Self, DocError> {
        let mut reader = Reader::default();
        let globals = reader.read(
            DocumentId::Globals,
            &frostlang::docs::globals(),
            Document::read_module,
        );
        let introduction =
            reader.read_pages(PageFamily::Introduction, frostlang::docs::introduction());
        let language = reader.read_pages(PageFamily::Language, frostlang::docs::language());
        let host = reader.read_pages(PageFamily::Host, host_pages);
        let mut dropped = Dropped::default();
        let mut read_modules = BTreeMap::new();
        let mut items = BTreeMap::from([(DocumentId::Globals, Items::globals())]);
        for ModuleToAssemble {
            path,
            docs,
            items: module_items,
        } in modules
        {
            let Some(mut module) = reader.read_module(&path, docs) else {
                continue;
            };
            if let Some(module_items) = module_items {
                // A partial set documents one configuration, so it leaves out what that lacks;
                // a complete set documents every configuration, so it keeps everything.
                if completeness == Completeness::Partial {
                    module.drop_absent(&path, &module_items, &mut dropped);
                }
                items.insert(module_id(&path), module_items);
            }
            read_modules.insert(path, module);
        }
        let Reader { origins, failures } = reader;
        DocError::unless_any(failures)?;
        let documents = Documents {
            globals: globals.expect("documentation that cannot be read leaves a failure"),
            introduction,
            language,
            host,
            modules: read_modules,
        };
        let resolver = Resolver::new(&documents, completeness, dropped);
        Ok(Self {
            documents,
            origins,
            resolver,
            items,
        })
    }

    /// The documents of `scope`, the globals' document or a module's own: the globals', or each of the module's.
    pub(crate) fn documents_of(&self, scope: &DocumentId) -> Vec<DocumentId> {
        match scope {
            DocumentId::Module { path } => self.documents.modules[path]
                .documents(path)
                .map(|(document, _)| document)
                .collect(),
            _ => vec![scope.clone()],
        }
    }

    /// The entries, types, examples, and links of `document`, one of the assembly's, each with where it sits.
    pub(crate) fn walk(&self, document: &DocumentId) -> Contents<'_> {
        let content = self
            .documents
            .get(document)
            .expect("the document is one of the assembly's");
        Contents::of(&content.summary, &content.body)
    }

    /// Where the Markdown of `document`, one of the assembly's, came from.
    pub(crate) fn origin(&self, document: &DocumentId) -> &MarkdownOrigin {
        &self.origins[document]
    }

    /// What is known of the items whose entries `document` holds: the globals', or the live module's, where the assembly has it.
    pub(crate) fn items_of(&self, document: &DocumentId) -> Option<&Items> {
        self.items.get(&scope_of(document)?)
    }

    /// Resolves each link of `document`, one of the assembly's.
    pub(crate) fn links(&self, document: &DocumentId) -> DocumentLinks {
        let origin = self.origin(document);
        let mut links = DocumentLinks {
            failures: Vec::new(),
            references: Vec::new(),
            targets: HashMap::new(),
        };
        for link in self.walk(document).links {
            let resolved = match link.target {
                FrostLink::Path {
                    path,
                    disambiguator,
                } => self.resolve_path_link(document, disambiguator, path),
                FrostLink::Section { path, section } => {
                    self.resolve_section_link(document, path, section)
                }
            };
            match resolved {
                Ok(target) => {
                    if let Some(target) = &target {
                        links
                            .references
                            .push((target.clone(), link.referrer(document)));
                    }
                    links.targets.insert(link.target.to_link_target(), target);
                }
                Err(problem) => {
                    let item = link.item.map(FoundItem::name);
                    let failure = Failure::at(origin, document.clone(), item, problem);
                    links.failures.push(failure);
                }
            }
        }
        links
    }

    /// What the link to `path` with `disambiguator`, written in `document`, points to: `None` where unavailable.
    fn resolve_path_link(
        &self,
        document: &DocumentId,
        disambiguator: Option<Disambiguator>,
        path: &str,
    ) -> Result<Option<Target>, Problem> {
        match self.resolver.resolve_link(document, disambiguator, path) {
            Resolution::Found(target) => Ok(Some(target)),
            Resolution::Unavailable => Ok(None),
            Resolution::Broken => Err(Problem::BrokenLink {
                path: path.to_string(),
                disambiguator,
            }),
            Resolution::Ambiguous(targets) => Err(Problem::AmbiguousLink {
                path: path.to_string(),
                disambiguator,
                candidates: self.resolver.candidates(document, path, targets),
            }),
        }
    }

    /// What the link to the section named `section` of the document at `path`, written in `document`, points to:
    /// `None` where unavailable.
    fn resolve_section_link(
        &self,
        document: &DocumentId,
        path: &str,
        section: &str,
    ) -> Result<Option<Target>, Problem> {
        match self.resolver.resolve_section_link(document, path, section) {
            SectionResolution::Found(target) => Ok(Some(target)),
            SectionResolution::Unavailable => Ok(None),
            SectionResolution::NoDocument => Err(Problem::BrokenSectionLink {
                path: path.to_string(),
                section: section.to_string(),
            }),
            SectionResolution::NoSection(document) => Err(Problem::UnknownSection {
                path: path.to_string(),
                section: section.to_string(),
                document,
            }),
            SectionResolution::Ambiguous(documents) => Err(Problem::AmbiguousSectionLink {
                path: path.to_string(),
                section: section.to_string(),
                documents,
            }),
        }
    }
}

impl DocumentedModule<LinkTarget> {
    /// The namespace whose document `path` belongs in: the innermost holding it that has one, or `None` for the module's own.
    fn namespace_holding(&self, path: &str) -> Option<&str> {
        self.namespaces
            .keys()
            .filter(|namespace| path_within(namespace, path).is_some())
            .max_by_key(|namespace| namespace.len())
            .map(String::as_str)
    }

    /// Drops from this, the module at `path`, what `items` lacks: the documents of absent namespaces, and the entries naming nothing.
    /// Notes in `dropped` the paths of the entries and types dropped, the namespaces whose documents were,
    /// and the sections within the entries dropped.
    fn drop_absent(&mut self, path: &str, items: &Items, dropped: &mut Dropped) {
        let dropped_items = dropped.items.entry(path.to_string()).or_default();
        self.namespaces.retain(|namespace, content| {
            if items.has_namespace(namespace) {
                return true;
            }
            let contents = Contents::of(&content.summary, &content.body);
            dropped_items.extend(contents.documented().map(str::to_string));
            dropped_items.insert(namespace.clone());
            false
        });
        let own = std::iter::once((module_id(path), &mut self.own));
        let namespaces = self
            .namespaces
            .iter_mut()
            .map(|(namespace, content)| (namespace_id(path, namespace), content));
        for (document, content) in own.chain(namespaces) {
            let mut entries = DroppedEntries {
                paths: &mut *dropped_items,
                sections: BTreeSet::new(),
            };
            drop_entries(&mut content.body, items, None, &mut entries);
            if !entries.sections.is_empty() {
                dropped.sections.insert(document, entries.sections);
            }
        }
    }
}

/// The problems with the page named `name`, which follows the page named `previous` (if any) in its family:
/// a misnamed page, then a misplaced one.
fn page_name_problems(name: &str, previous: Option<&str>) -> impl Iterator<Item = Problem> {
    let misnamed = (!name.split('.').all(is_identifier_like)).then_some(Problem::MisnamedPage);
    let misplaced = name.rsplit_once('.').and_then(|(parent, _)| {
        let follows_parent = previous
            .is_some_and(|previous| previous == parent || path_within(parent, previous).is_some());
        (!follows_parent).then(|| Problem::MisplacedPage {
            parent: parent.to_string(),
        })
    });
    misnamed.into_iter().chain(misplaced)
}

/// Reads documents, noting where each came from and each failure to read one.
#[derive(Default)]
struct Reader {
    origins: BTreeMap<DocumentId, MarkdownOrigin>,
    failures: Vec<Failure>,
}

impl Reader {
    fn read<T>(
        &mut self,
        document: DocumentId,
        docs: &MarkdownSource,
        read: impl FnOnce(&MarkdownSource) -> Result<T, crate::IngestError>,
    ) -> Option<T> {
        self.origins.insert(document.clone(), docs.origin().clone());
        read(docs)
            .map_err(|error| self.fail(docs.origin(), document, None, Problem::Unreadable(error)))
            .ok()
    }

    /// Notes the failure that [`Failure::at`] makes of these.
    fn fail(
        &mut self,
        origin: &MarkdownOrigin,
        document: DocumentId,
        item: Option<&str>,
        problem: Problem,
    ) {
        let failure = Failure::at(origin, document, item, problem);
        self.failures.push(failure);
    }

    /// Reads `pages`, the pages of `family` in reading order, noting each that breaks the rules for a page's name
    /// (see [`DocSet::from_importer_with_host_pages`](crate::DocSet::from_importer_with_host_pages) and [`Problem`]).
    /// Of pages sharing a name, only the first is read.
    fn read_pages(&mut self, family: PageFamily, pages: &[MarkdownSource]) -> Vec<Document> {
        let mut names_seen = BTreeSet::new();
        let mut previous: Option<&str> = None;
        let mut read = Vec::new();
        for docs in pages {
            let name = docs.name();
            let document = page_id(family, name);
            for problem in page_name_problems(name, previous) {
                self.fail(docs.origin(), document.clone(), None, problem);
            }
            previous = Some(name);
            if !names_seen.insert(name) {
                self.fail(docs.origin(), document, None, Problem::DuplicatePage);
                continue;
            }
            read.extend(self.read(document, docs, Document::read_page));
        }
        read
    }

    /// Reads `docs`, the documentation of the module at `path`, its own document first,
    /// noting what breaks the rules for a module's documents.
    fn read_module(
        &mut self,
        path: &str,
        docs: &[MarkdownSource],
    ) -> Option<DocumentedModule<LinkTarget>> {
        let (own_docs, namespace_docs) = docs.split_first()?;
        let own_document = module_id(path);
        // A module's name holds no `.`; a namespace document's does, so a first document with one is out of order.
        if own_docs.name().contains('.') {
            let problem = Problem::OwnDocumentNotFirst;
            self.fail(own_docs.origin(), own_document, None, problem);
            return None;
        }
        let own = self.read(own_document.clone(), own_docs, Document::read_module);
        let mut namespaces = BTreeMap::new();
        let mut namespaces_seen = BTreeSet::new();
        for docs in namespace_docs {
            let namespace = path_within(own_docs.name(), docs.name())
                .filter(|namespace| namespace.split('.').all(is_identifier_like_and_not_keyword));
            let Some(namespace) = namespace else {
                let module = own_docs.name().to_string();
                let problem = Problem::MisnamedDocument { module };
                self.fail(docs.origin(), own_document.clone(), None, problem);
                continue;
            };
            let document = namespace_id(path, namespace);
            // Only the first document of a namespace is read, so its origin is the one recorded.
            if !namespaces_seen.insert(namespace) {
                self.fail(docs.origin(), document, None, Problem::DuplicateDocument);
                continue;
            }
            if let Some(read) = self.read(document, docs, Document::read_module) {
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
    fn check_arrangement(&mut self, path: &str, module: &DocumentedModule<LinkTarget>) {
        let mut entries_seen = BTreeSet::new();
        let mut types_seen = BTreeSet::new();
        for (document, content) in module.documents(path) {
            let namespace = match &document {
                DocumentId::Namespace { namespace, .. } => Some(namespace.as_str()),
                _ => None,
            };
            let origin = self.origins[&document].clone();
            let contents = Contents::of(&content.summary, &content.body);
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

/// What [`drop_entries`] notes of the entries it drops from a document.
struct DroppedEntries<'a> {
    /// The entries' paths.
    paths: &'a mut BTreeSet<String>,
    /// The names of the sections within the entries.
    sections: BTreeSet<String>,
}

/// Drops from `blocks` the entries naming none of `module_items`, noting them in `dropped`.
/// `member_of` is the type enclosing `blocks`, if any.
fn drop_entries(
    blocks: &mut Vec<Block>,
    module_items: &Items,
    member_of: Option<&str>,
    dropped: &mut DroppedEntries,
) {
    blocks.retain_mut(|block| match block {
        Block::Entry {
            path,
            summary,
            body,
            ..
        } if module_items.names_nothing(path, member_of) => {
            dropped.paths.insert(path.clone());
            let sections = Contents::of(summary, body).sections;
            dropped
                .sections
                .extend(sections.into_iter().map(str::to_string));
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
