//! The documentation of `frost` itself, checked against what it installs.
//!
//! White-box: the crate is a binary alone, so a test outside it cannot reach its pages or its importer.

use crate::{host_pages, importer};

#[test]
fn frost_s_own_documentation_passes_its_checks() {
    // Its pages' examples run against the importer `frost` gives a script outside any directory.
    if let Err(error) = frostlang_doc::check_host(&host_pages(), &importer(None)) {
        panic!("{error}");
    }
}

#[test]
fn frost_documents_itself_on_its_page_and_the_page_under_it() {
    let pages = host_pages();
    let names: Vec<&str> = pages.iter().map(frostlang::MarkdownSource::name).collect();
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
