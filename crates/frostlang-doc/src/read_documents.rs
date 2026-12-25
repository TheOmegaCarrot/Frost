//! Reading a set's documents and arranging them: the stage before their links are resolved.

use std::collections::{BTreeMap, BTreeSet};

use frostlang::docs::MarkdownOrigin;
use frostlang::{
    DocSetInput, MarkdownSource, ModuleMarkdown, is_identifier_like,
    is_identifier_like_and_not_keyword,
};

use crate::Document;
use crate::documents::{Documents, ModuleKind, claimed_roots, module_id, namespace_id, page_id};
use crate::failure::{DocError, Failure, Problem};
use crate::place::{DocumentId, PageFamily};
use crate::resolve::path_within;
use crate::walk::Contents;

#[cfg(test)]
mod page_names_tests;

/// Where the Markdown of each document of a set came from.
pub(crate) type Origins = BTreeMap<DocumentId, MarkdownOrigin>;

/// Reads and arranges `input`'s documents, their Frost links not yet resolved: each has no target.
/// Fails where any document cannot be read,
/// or any module, document, page, or entry is misnamed or misplaced (see [`DocSet::build`](crate::DocSet::build)).
pub(crate) fn read_documents(input: &DocSetInput) -> Result<(Documents, Origins), DocError> {
    let mut reader = Reader::default();
    let globals = reader.read(DocumentId::Globals, input.globals(), Document::read_module);
    let mut documents = Vec::from_iter(globals);
    documents.extend(reader.read_pages(PageFamily::Introduction, input.introduction()));
    documents.extend(reader.read_pages(PageFamily::Language, input.language()));
    documents.extend(reader.read_pages(PageFamily::Host, input.host_pages()));
    // By path, the order a set holds modules in.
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
        modules.insert(path, reader.read_module(path, docs));
    }
    documents.extend(modules.into_values().flatten());
    let Reader { origins, failures } = reader;
    DocError::unless_any(failures)?;
    Ok((Documents(documents), origins))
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
    origins: Origins,
    failures: Vec<Failure>,
}

impl Reader {
    /// Reads `docs`, the Markdown of `document`, by `read`, noting why it cannot be read where it cannot.
    fn read(
        &mut self,
        document: DocumentId,
        docs: &MarkdownSource,
        read: impl FnOnce(&MarkdownSource) -> Result<Document, Problem>,
    ) -> Option<(DocumentId, Document)> {
        self.origins.insert(document.clone(), docs.origin().clone());
        match read(docs) {
            Ok(content) => Some((document, content)),
            Err(problem) => {
                self.fail(docs.origin(), document, None, problem);
                None
            }
        }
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
    fn read_pages(
        &mut self,
        family: PageFamily,
        pages: &[MarkdownSource],
    ) -> Vec<(DocumentId, Document)> {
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
    /// Gives its own document, then its namespaces', in path order.
    fn read_module(&mut self, path: &str, docs: &ModuleMarkdown) -> Vec<(DocumentId, Document)> {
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
                namespaces.insert(namespace, read);
            }
        }
        let documents = Vec::from_iter(own.into_iter().chain(namespaces.into_values()));
        self.check_arrangement(&documents);
        documents
    }

    /// Notes each entry of `module`, the documents of one module, in the wrong one of them (other than a type's member),
    /// each entry for a namespace with a document of its own, and each entry or type documented in more than one of them.
    fn check_arrangement(&mut self, module: &[(DocumentId, Document)]) {
        let namespaces: BTreeSet<&str> = module
            .iter()
            .filter_map(|(document, _)| document.namespace())
            .collect();
        // The namespace whose document `path` belongs in: the innermost holding it that has one, or `None` for the module's own.
        let namespace_holding = |path: &str| {
            namespaces
                .iter()
                .copied()
                .filter(|namespace| path_within(namespace, path).is_some())
                .max_by_key(|namespace| namespace.len())
        };
        let mut entries_seen = BTreeSet::new();
        let mut types_seen = BTreeSet::new();
        for (document, content) in module {
            let origin = self.origins[document].clone();
            let contents = Contents::of(content);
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
                let belongs_in = namespace_holding(entry.path);
                let misplaced = entry.member_of.is_none() && belongs_in != document.namespace();
                // At most one problem per entry, so only an entry in its place counts toward documenting its path twice.
                let problem = if namespaces.contains(entry.path) {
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
