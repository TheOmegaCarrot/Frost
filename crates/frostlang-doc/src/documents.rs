//! The documents of a set, arranged by what they document.

use std::collections::BTreeMap;

use crate::Document;
use crate::place::DocumentId;

/// The path prefix of the introduction's pages, as `intro.welcome`.
pub(crate) const INTRODUCTION: &str = "intro";

/// The path prefix of the language reference's pages, as `lang.overview`.
pub(crate) const LANGUAGE: &str = "lang";

/// The documents of a set, whose links point to `L`.
#[derive(Clone, Debug)]
pub(crate) struct Documents<L> {
    pub(crate) globals: Document<L>,
    pub(crate) introduction: Vec<Document<L>>,
    pub(crate) language: Vec<Document<L>>,
    pub(crate) modules: BTreeMap<String, DocumentedModule<L>>,
}

impl<L> Documents<L> {
    /// Each document with its identity, in reading order (see [`DocSet::documents`](crate::DocSet::documents)).
    pub(crate) fn iter(&self) -> impl Iterator<Item = (DocumentId, &Document<L>)> {
        let globals = std::iter::once((DocumentId::Globals, &self.globals));
        let pages = self.pages();
        let modules = self
            .modules
            .iter()
            .flat_map(|(path, module)| module.documents(path));
        globals.chain(pages).chain(modules)
    }

    /// The pages about the language, each with its identity, in reading order.
    pub(crate) fn pages(&self) -> impl Iterator<Item = (DocumentId, &Document<L>)> {
        let introduction = self
            .introduction
            .iter()
            .map(|page| (page_id(INTRODUCTION, &page.name), page));
        let language = self
            .language
            .iter()
            .map(|page| (page_id(LANGUAGE, &page.name), page));
        introduction.chain(language)
    }

    /// The content of `document`, if it is one of these.
    pub(crate) fn get(&self, document: &DocumentId) -> Option<&Document<L>> {
        match document {
            DocumentId::Globals => Some(&self.globals),
            DocumentId::Module { path } => Some(&self.modules.get(path)?.own),
            DocumentId::Namespace { module, namespace } => {
                self.modules.get(module)?.namespaces.get(namespace)
            }
            DocumentId::Page { .. } => self
                .pages()
                .find(|(page, _)| page == document)
                .map(|(_, content)| content),
        }
    }

    /// These documents, each replaced by what `f` gives for it and its identity.
    pub(crate) fn map<M>(
        self,
        mut f: impl FnMut(&DocumentId, Document<L>) -> Document<M>,
    ) -> Documents<M> {
        let globals = f(&DocumentId::Globals, self.globals);
        let mut pages = |prefix: &str, pages: Vec<Document<L>>| -> Vec<Document<M>> {
            pages
                .into_iter()
                .map(|page| f(&page_id(prefix, &page.name), page))
                .collect()
        };
        let introduction = pages(INTRODUCTION, self.introduction);
        let language = pages(LANGUAGE, self.language);
        let modules = self
            .modules
            .into_iter()
            .map(|(path, module)| {
                let module = module.map(&path, &mut f);
                (path, module)
            })
            .collect();
        Documents {
            globals,
            introduction,
            language,
            modules,
        }
    }
}

// The identity of each document, derived from where it sits in a set.
// Reading the documents and arranging them both derive it, so these alone spell it, and the two agree.

/// The identity of the page named `name`, whose path begins with `prefix`.
pub(crate) fn page_id(prefix: &str, name: &str) -> DocumentId {
    DocumentId::Page {
        path: format!("{prefix}.{name}"),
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

/// The documentation of one module: its own document, and those of its namespaces documented in documents of their own.
///
/// `L` is what its links point to, as for a [`Document`]: in a [`DocSet`](crate::DocSet), a [`ResolvedLink`](crate::ResolvedLink).
#[derive(Clone, Debug)]
pub struct DocumentedModule<L> {
    pub(crate) own: Document<L>,
    pub(crate) namespaces: BTreeMap<String, Document<L>>,
}

impl<L> DocumentedModule<L> {
    /// The module's own document.
    pub fn own(&self) -> &Document<L> {
        &self.own
    }

    /// The documents of the module's namespaces, each with the namespace's path within the module, in path order.
    pub fn namespaces(&self) -> impl Iterator<Item = (&str, &Document<L>)> {
        self.namespaces
            .iter()
            .map(|(namespace, document)| (namespace.as_str(), document))
    }

    /// Each document of the module at `path`, with its identity: its own, then its namespaces'.
    pub(crate) fn documents<'a>(
        &'a self,
        path: &'a str,
    ) -> impl Iterator<Item = (DocumentId, &'a Document<L>)> {
        let own = std::iter::once((module_id(path), &self.own));
        let namespaces = self
            .namespaces
            .iter()
            .map(move |(namespace, content)| (namespace_id(path, namespace), content));
        own.chain(namespaces)
    }

    /// The module at `path`, each of its documents replaced by what `f` gives for it and its identity.
    pub(crate) fn map<M>(
        self,
        path: &str,
        mut f: impl FnMut(&DocumentId, Document<L>) -> Document<M>,
    ) -> DocumentedModule<M> {
        let own = f(&module_id(path), self.own);
        let namespaces = self
            .namespaces
            .into_iter()
            .map(|(namespace, content)| {
                let content = f(&namespace_id(path, &namespace), content);
                (namespace, content)
            })
            .collect();
        DocumentedModule { own, namespaces }
    }
}

/// Whether a set holds every module its links may point to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Completeness {
    /// Every module of a build: every link resolves.
    Complete,
    /// Some modules: links to what it leaves out are [unavailable](crate::Resolution::Unavailable), left for a complete set.
    Partial,
}
