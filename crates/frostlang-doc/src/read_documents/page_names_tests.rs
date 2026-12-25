//! The rules for a page's name, in every family.
//!
//! White-box: the core's pages are fixed in `frostlang`, so no set built through the public API
//! holds a core page breaking the rules; the host's pages, which the public API takes, are tested in `tests/host_pages.rs`.

use frostlang::MarkdownSource;

use crate::failure::Problem;
use crate::place::{DocumentId, PageFamily};
use crate::read_documents::Reader;

/// A page named `name`, with a title and a summary.
fn page(name: &'static str) -> MarkdownSource {
    MarkdownSource::new(name, "a test", format!("# {name}\n\nAbout {name}.\n"))
}

#[test]
fn every_family_s_page_names_follow_the_rules() {
    // `a.x` follows `b`, not `a`; `a` repeats; `two words` is no identifier.
    let pages = [
        page("a"),
        page("b"),
        page("a.x"),
        page("a"),
        page("two words"),
    ];
    for family in PageFamily::ALL {
        let mut reader = Reader::default();
        let read = reader.read_pages(family, &pages);
        let names: Vec<&str> = read.iter().map(|(_, page)| page.name.as_str()).collect();
        assert_eq!(
            names,
            ["a", "b", "a.x", "two words"],
            "{family:?}: every page is read but a repeated one"
        );
        let found: Vec<(DocumentId, Problem)> = reader
            .failures
            .into_iter()
            .map(|failure| (failure.location.document, failure.problem))
            .collect();
        let at = |name: &str| DocumentId::Page {
            family,
            name: name.to_string(),
        };
        assert_eq!(
            found,
            [
                (
                    at("a.x"),
                    Problem::MisplacedPage {
                        parent: "a".to_string()
                    }
                ),
                (at("a"), Problem::DuplicatePage),
                (at("two words"), Problem::MisnamedPage),
            ],
            "{family:?}"
        );
    }
}
