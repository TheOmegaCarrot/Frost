//! The documentation of `frost`, checked against what it installs.
//!
//! White-box: the crate is a binary alone, so a test outside it cannot reach its documentation or its importer.

use frostlang::MarkdownSource;
use frostlang_doc::{DocSet, DocumentId};

use crate::{doc_set_input, host_pages, importer};

#[test]
fn frost_s_own_documentation_passes_its_checks() {
    // Building the set from the input resolves every link across the first-party documentation;
    // the pages' examples run against the importer `frost` gives a script outside any directory.
    if let Err(error) = frostlang_doc::check_host(&doc_set_input(), &importer(None)) {
        panic!("{error}");
    }
}

#[test]
fn frost_documents_exactly_the_extensions_it_installs() {
    let installed: Vec<String> = importer(None)
        .modules()
        .iter()
        .map(|module| module.path().to_string())
        .filter(|path| path.starts_with("ext."))
        .collect();
    let input = doc_set_input();
    let mut documented: Vec<&str> = input
        .modules()
        .map(|(path, _)| path)
        .filter(|path| path.starts_with("ext."))
        .collect();
    documented.sort_unstable();
    assert_eq!(
        documented, installed,
        "the importer and the documentation are made from one list"
    );
}

#[test]
fn each_module_s_and_namespace_s_document_is_titled_by_its_path() {
    let set = DocSet::build(&doc_set_input()).unwrap_or_else(|error| panic!("{error}"));
    let titled: Vec<(String, &str)> = set
        .documents()
        .filter_map(|(document, content)| {
            let path = match document {
                DocumentId::Module { path } => path.clone(),
                DocumentId::Namespace { module, namespace } => format!("{module}.{namespace}"),
                DocumentId::Globals | DocumentId::Page { .. } => return None,
            };
            Some((path, content.title.as_str()))
        })
        .collect();
    assert!(!titled.is_empty(), "`frost` documents modules");
    for (path, title) in titled {
        assert_eq!(title, path, "the heading of the documentation of `{path}`");
    }
}

#[test]
fn frost_documents_itself_on_its_page_and_the_page_under_it() {
    let pages = host_pages();
    let names: Vec<&str> = pages.iter().map(MarkdownSource::name).collect();
    assert_eq!(
        names,
        ["frost", "frost.data"],
        "linked to as `host.frost` and `host.frost.data`, in reading order"
    );
    assert!(
        pages.iter().all(|page| page.markdown().is_some()),
        "the build keeps the pages' Markdown, for the `docs` subcommand"
    );
}
