//! Building a `DocSet`: the documents it holds, what a link's path resolves to, and the core's own documentation.

use frostlang::stdlib::StdlibConfig;
use frostlang::{DocSetInput, MarkdownSource, ModuleMarkdown, Stdlib};
use frostlang_doc::{DocSet, DocumentId, PageFamily, Problem, Target, check_core};

use crate::geometry::{self, at, failures, problems};
use crate::helpers::{
    linking_document, linking_page, links_section, module_paths, page, pages_of, target_of,
};

/// The extension's document.
fn geometry_document() -> DocumentId {
    DocumentId::Module {
        path: "ext.geometry".to_string(),
    }
}

/// An entry of the extension's documentation.
fn geometry_entry(path: &str) -> Target {
    Target::Entry {
        document: geometry_document(),
        path: path.to_string(),
    }
}

/// A type of the extension's documentation.
fn geometry_type(name: &str) -> Target {
    Target::Type {
        document: geometry_document(),
        name: name.to_string(),
    }
}

/// The complete standard library, in its default configuration.
fn complete_stdlib() -> Stdlib {
    Stdlib::complete(StdlibConfig::default())
}

// -- Building --

#[test]
fn a_set_holds_the_core_documentation() {
    let input = DocSetInput::new();
    let set = DocSet::build(&input).expect("the core's documentation builds");
    let globals = set
        .document(&DocumentId::Globals)
        .expect("a set holds the globals' document");
    assert_eq!(globals.name, "globals");
    let names = |family| -> Vec<String> {
        pages_of(&set, family)
            .into_iter()
            .map(|page| page.name.clone())
            .collect()
    };
    let core_names = |pages: &[MarkdownSource]| -> Vec<String> {
        pages.iter().map(|docs| docs.name().to_string()).collect()
    };
    assert_eq!(
        names(PageFamily::Introduction),
        core_names(input.introduction()),
        "the introduction's pages are the core's, in order"
    );
    assert_eq!(
        names(PageFamily::Language),
        core_names(input.language()),
        "the reference's pages are the core's, in order"
    );
    assert!(
        module_paths(&set).is_empty(),
        "a set of the core alone holds no module"
    );
    assert!(
        names(PageFamily::Host).is_empty(),
        "a set of the core alone holds no host page"
    );
}

#[test]
fn a_set_lists_its_documents_in_reading_order_with_their_content() {
    // Two extensions, given out of path order, one with documents for a namespace and one under it.
    let titled = |name: &'static str, title: &str| {
        MarkdownSource::new(name, "a test", format!("# {title}\n\nAbout {title}.\n"))
    };
    let zeta = ModuleMarkdown::new(titled("zeta", "Zeta"));
    let alpha = ModuleMarkdown::new(titled("alpha", "Alpha"))
        .with_namespace(titled("alpha.beta.gamma", "Gamma"))
        .with_namespace(titled("alpha.beta", "Beta"));
    let input = DocSetInput::new()
        .with_stdlib(&complete_stdlib())
        .with_extension(zeta)
        .with_extension(alpha);
    let set = DocSet::build(&input).expect("the set builds");
    let documents: Vec<DocumentId> = set
        .documents()
        .map(|(document, _)| document.clone())
        .collect();

    let core = std::iter::once(DocumentId::Globals)
        .chain(
            input
                .introduction()
                .iter()
                .map(|docs| page(PageFamily::Introduction, docs.name())),
        )
        .chain(
            input
                .language()
                .iter()
                .map(|docs| page(PageFamily::Language, docs.name())),
        );
    let core: Vec<DocumentId> = core.collect();
    assert_eq!(
        documents[..core.len()],
        core,
        "the globals come first, then the introduction's pages and the reference's, in the core's order"
    );

    let namespace = |namespace: &str| DocumentId::Namespace {
        module: "ext.alpha".to_string(),
        namespace: namespace.to_string(),
    };
    let modules: Vec<DocumentId> = documents[core.len()..]
        .iter()
        .filter(|document| {
            document
                .module()
                .is_some_and(|module| module.starts_with("ext."))
        })
        .cloned()
        .collect();
    assert_eq!(
        modules,
        [
            DocumentId::Module {
                path: "ext.alpha".to_string()
            },
            namespace("beta"),
            namespace("beta.gamma"),
            DocumentId::Module {
                path: "ext.zeta".to_string()
            },
        ],
        "modules in path order, each its own document, then its namespaces' in path order"
    );

    for (document, content) in set.documents() {
        assert_eq!(
            set.document(document),
            Some(content),
            "{document}'s content is found by its identity"
        );
    }
    let gamma = set
        .document(&namespace("beta.gamma"))
        .expect("the namespace's document is the set's");
    assert_eq!(gamma.title, "Gamma");

    let missing = [
        page(PageFamily::Language, "missing"),
        page(PageFamily::Host, "missing"),
        DocumentId::Module {
            path: "ext.missing".to_string(),
        },
        namespace("missing"),
        DocumentId::Namespace {
            module: "ext.missing".to_string(),
            namespace: "beta".to_string(),
        },
    ];
    for document in missing {
        assert_eq!(set.document(&document), None, "{document} is not the set's");
    }
}

#[test]
fn a_set_mounts_extensions_under_ext() {
    let input = DocSetInput::new()
        .with_stdlib(&complete_stdlib())
        .with_extension(geometry::docs(""));
    let set = DocSet::build(&input).expect("the set builds");
    let extensions: Vec<&str> = module_paths(&set)
        .into_iter()
        .filter(|path| !path.starts_with("std."))
        .collect();
    assert_eq!(extensions, ["ext.geometry"]);
}

#[test]
fn a_set_with_unreadable_documentation_fails() {
    let docs = MarkdownSource::new("broken", "the broken docs", "No title.\n");
    let input = DocSetInput::new().with_extension(ModuleMarkdown::new(docs));
    let failures = failures(DocSet::build(&input));
    let [failure] = failures.as_slice() else {
        panic!("one failure, not {failures:?}");
    };
    assert!(
        matches!(failure.problem, Problem::Invalid { .. }),
        "{failure}"
    );
    assert_eq!(
        failure.location.document,
        DocumentId::Module {
            path: "ext.broken".to_string()
        }
    );
}

#[test]
fn a_set_holds_exactly_the_modules_its_input_documents() {
    let math = Stdlib::new()
        .with_module(frostlang::stdlib::math())
        .expect("an empty standard library accepts any module");
    let notes = ModuleMarkdown::new(MarkdownSource::new(
        "notes",
        "the notes docs",
        r"# Notes

A host component.
",
    ));
    let input = DocSetInput::new()
        .with_stdlib(&math)
        .with_extension(geometry::docs(""))
        .with_component(notes);
    let set = DocSet::build(&input).expect("the set builds");
    assert_eq!(
        module_paths(&set),
        ["ext.geometry", "notes", "std.math"],
        "the extension under `ext`, the component at its name, and the one standard library module under `std`, \
         in path order; no other standard library module"
    );
}

// -- Links --

#[test]
fn links_into_standard_library_modules_the_set_lacks_have_no_target() {
    let paths = ["std.math", "std.math.pi", "std.fs.raed"];
    let set = geometry::set(&links_section(&paths));
    for path in paths {
        assert_eq!(
            target_of(&set, &geometry_document(), path),
            None,
            "`{path}` names something in a standard library module whose documentation the set lacks, \
             and whatever follows the module's name is not checked"
        );
    }
}

#[test]
fn a_set_fails_on_each_link_to_nothing() {
    // Nothing the set holds, nor anything in a standard library module it lacks:
    // though the set holds no such module's documentation, a misspelled module's name is known to name nothing.
    let paths = [
        "missing",
        "ext.geometry.missing",
        "ext.missing",
        "ext.missing.thing",
        "elsewhere.thing",
        "lang.missing",
        "std",
        "std.missing",
        "std.maht.floor",
    ];
    let input = DocSetInput::new().with_extension(geometry::docs(&links_section(&paths)));
    let expected = paths.map(|path| {
        let problem = Problem::BrokenLink {
            path: path.to_string(),
            disambiguator: None,
        };
        (at(None), problem)
    });
    assert_eq!(problems(&failures(DocSet::build(&input))), expected);
}

#[test]
fn links_resolve_to_documents_and_items() {
    let page_target = |family, name| Target::Document {
        document: page(family, name),
    };
    let cases = [
        ("double", geometry_entry("double")),
        ("pen", geometry_type("pen")),
        ("pen.ink", geometry_entry("pen.ink")),
        (
            "ext.geometry",
            Target::Document {
                document: geometry_document(),
            },
        ),
        ("ext.geometry.units.half", geometry_entry("units.half")),
        (
            "intro.welcome",
            page_target(PageFamily::Introduction, "welcome"),
        ),
        (
            "lang.overview",
            page_target(PageFamily::Language, "overview"),
        ),
        (
            "map",
            Target::Entry {
                document: DocumentId::Globals,
                path: "map".to_string(),
            },
        ),
    ];
    let paths = cases.each_ref().map(|(path, _)| *path);
    let set = geometry::set(&links_section(&paths));
    for (path, target) in cases {
        assert_eq!(
            target_of(&set, &geometry_document(), path),
            Some(target),
            "`{path}`"
        );
    }
}

#[test]
fn a_page_s_links_resolve_only_absolutely() {
    let with_page = |path| {
        DocSetInput::new()
            .with_extension(geometry::docs(""))
            .with_host_pages([linking_page(&[path])])
    };
    let set = DocSet::build(&with_page("ext.geometry.double")).expect("the set builds");
    assert_eq!(
        target_of(&set, &linking_document(), "ext.geometry.double"),
        Some(geometry_entry("double"))
    );
    let failures = failures(DocSet::build(&with_page("double")));
    assert!(
        matches!(failures.as_slice(), [failure] if matches!(&failure.problem, Problem::BrokenLink { path, .. } if path == "double")),
        "`double` is relative to a module: {failures:?}"
    );
}

// -- The core --

#[test]
fn the_core_documentation_passes_its_check() {
    if let Err(error) = check_core() {
        panic!("{error}");
    }
}

#[test]
fn every_standard_library_module_is_documented() {
    let stdlib = complete_stdlib();
    let input = DocSetInput::new().with_stdlib(&stdlib);
    let documented: Vec<(String, String)> = input
        .modules()
        .map(|(path, docs)| (path.to_string(), docs.name().to_string()))
        .collect();
    let expected: Vec<(String, String)> = stdlib
        .modules()
        .iter()
        .map(|module| (format!("std.{}", module.name()), module.name().to_string()))
        .collect();
    assert_eq!(
        documented, expected,
        "each standard library module is documented at `std.<name>`, by documentation named for it"
    );
}

#[test]
fn a_set_with_the_complete_standard_library_holds_every_module_of_it() {
    let stdlib = complete_stdlib();
    let set = DocSet::build(&DocSetInput::new().with_stdlib(&stdlib))
        .expect("the core's and the standard library's documentation build, their links resolving");
    let mut expected: Vec<String> = stdlib
        .modules()
        .iter()
        .map(|module| format!("std.{}", module.name()))
        .collect();
    expected.sort();
    assert_eq!(
        module_paths(&set),
        expected,
        "every standard library module is in the set, in path order"
    );
}
