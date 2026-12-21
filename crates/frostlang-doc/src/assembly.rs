//! Assembling documentation into a set whose links are not yet checked: the stage before a [`DocSet`](crate::DocSet).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use frostlang::docs::MarkdownOrigin;
use frostlang::{
    DocSetInput, MarkdownSource, ModuleMarkdown, is_identifier_like,
    is_identifier_like_and_not_keyword,
};

use crate::documents::{
    DocumentedModule, Documents, ModuleKind, claimed_roots, module_id, namespace_id, page_id,
};
use crate::failure::{DocError, Failure, Problem};
use crate::place::{DocumentId, PageFamily, Target};
use crate::resolve::{Resolution, Resolver, SectionResolution, path_within};
use crate::walk::{Contents, FoundItem, FrostLink};
use crate::{Disambiguator, Document, LinkTarget};

#[cfg(test)]
mod page_names_tests;

/// The documentation of a set, read and arranged, its links not yet checked.
pub(crate) struct Assembly {
    pub(crate) documents: Documents<LinkTarget>,
    origins: BTreeMap<DocumentId, MarkdownOrigin>,
    pub(crate) resolver: Resolver,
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
    /// The assembly of `input`'s documents, failing where any cannot be read,
    /// or any module, document, page, or entry is misnamed or misplaced (see [`DocSet::build`](crate::DocSet::build)).
    pub(crate) fn new(input: &DocSetInput) -> Result<Self, DocError> {
        let mut reader = Reader::default();
        let globals = reader.read(DocumentId::Globals, input.globals(), Document::read_module);
        let introduction = reader.read_pages(PageFamily::Introduction, input.introduction());
        let language = reader.read_pages(PageFamily::Language, input.language());
        let host = reader.read_pages(PageFamily::Host, input.host_pages());
        let mut modules = BTreeMap::new();
        let mut paths_seen = BTreeSet::new();
        for (path, docs) in input.modules() {
            let origin = docs.own().origin();
            if !is_module_name(path, docs.name()) {
                reader.fail(origin, module_id(path), None, Problem::MisnamedModule);
                continue;
            }
            // Only the first documentation of a module is read, so its origin is the one recorded.
            if !paths_seen.insert(path) {
                reader.fail(origin, module_id(path), None, Problem::DuplicateDocument);
                continue;
            }
            if let Some(module) = reader.read_module(path, docs) {
                modules.insert(path.to_string(), module);
            }
        }
        let Reader { origins, failures } = reader;
        DocError::unless_any(failures)?;
        let documents = Documents {
            globals: globals.expect("documentation that cannot be read leaves a failure"),
            introduction,
            language,
            host,
            modules,
        };
        let resolver = Resolver::new(&documents);
        Ok(Self {
            documents,
            origins,
            resolver,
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
}

/// Whether `name`, the name of the module mounted at `path`, is a module's name:
/// identifier-like and not a keyword, as an [`Importer`](frostlang::Importer) requires of a module's name;
/// and, for a host component, mounted at the root, not a root the documentation claims.
fn is_module_name(path: &str, name: &str) -> bool {
    let is_component = ModuleKind::of(path) == ModuleKind::Host;
    is_identifier_like_and_not_keyword(name)
        && !(is_component && claimed_roots().any(|root| root == name))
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
    /// (see [`DocSet::build`](crate::DocSet::build) and [`Problem`]).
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

    /// Reads `docs`, the documentation of the module at `path`, noting what breaks the rules for a module's documents.
    fn read_module(
        &mut self,
        path: &str,
        docs: &ModuleMarkdown,
    ) -> Option<DocumentedModule<LinkTarget>> {
        let own_document = module_id(path);
        let own = self.read(own_document.clone(), docs.own(), Document::read_module);
        let mut namespaces = BTreeMap::new();
        let mut namespaces_seen = BTreeSet::new();
        for namespace_docs in docs.namespaces() {
            let namespace = path_within(docs.name(), namespace_docs.name())
                .filter(|namespace| namespace.split('.').all(is_identifier_like_and_not_keyword));
            let origin = namespace_docs.origin();
            let Some(namespace) = namespace else {
                let module = docs.name().to_string();
                let problem = Problem::MisnamedDocument { module };
                self.fail(origin, own_document.clone(), None, problem);
                continue;
            };
            let document = namespace_id(path, namespace);
            // Only the first document of a namespace is read, so its origin is the one recorded.
            if !namespaces_seen.insert(namespace) {
                self.fail(origin, document, None, Problem::DuplicateDocument);
                continue;
            }
            if let Some(read) = self.read(document, namespace_docs, Document::read_module) {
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
