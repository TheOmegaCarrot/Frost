//! Building a `DocSet`, resolving links within it, and the references they make.

use frostlang::stdlib::StdlibConfig;
use frostlang::{DocSetInput, MarkdownSource, ModuleMarkdown, Stdlib};
use frostlang_doc::{
    DocSet, DocumentId, PageFamily, Problem, Resolution, ResolvedLink, Target, check_core,
};

use crate::geometry::{self, at, failures, problems};
use crate::helpers::page;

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
    assert_eq!(set.globals().name, "globals");
    let names = |pages: &[frostlang_doc::Document<ResolvedLink>]| -> Vec<String> {
        pages.iter().map(|page| page.name.clone()).collect()
    };
    let core_names = |pages: &[MarkdownSource]| -> Vec<String> {
        pages.iter().map(|docs| docs.name().to_string()).collect()
    };
    assert_eq!(
        names(set.introduction()),
        core_names(input.introduction()),
        "the introduction's pages are the core's, in order"
    );
    assert_eq!(
        names(set.language()),
        core_names(input.language()),
        "the reference's pages are the core's, in order"
    );
    assert_eq!(
        set.modules().count(),
        0,
        "a set of the core alone holds no module"
    );
    assert!(
        set.host_pages().is_empty(),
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
    let documents: Vec<DocumentId> = set.documents().map(|(document, _)| document).collect();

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
            set.document(&document),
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
    let extensions: Vec<&str> = set
        .modules()
        .map(|(path, _)| path)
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
        matches!(failure.problem, Problem::Unreadable(_)),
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
    let modules: Vec<&str> = set.modules().map(|(path, _)| path).collect();
    assert_eq!(
        modules,
        ["ext.geometry", "notes", "std.math"],
        "the extension under `ext`, the component at its name, and the one standard library module under `std`, \
         in path order; no other standard library module"
    );
}

// -- Resolution --

#[test]
fn links_into_standard_library_modules_the_set_lacks_are_unavailable() {
    let set = geometry::set("");
    let from = geometry_document();
    for path in ["std.math", "std.math.pi", "std.fs.raed"] {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Unavailable,
            "`{path}` names something in a standard library module whose documentation the set lacks, \
             whatever follows the module's name"
        );
    }
}

#[test]
fn links_to_nothing_are_broken() {
    let set = geometry::set("");
    let from = geometry_document();
    for path in [
        "missing",
        "ext.geometry.missing",
        "ext.missing",
        "ext.missing.thing",
        "elsewhere.thing",
        "lang.missing",
        "std.missing",
        "std.maht.floor",
    ] {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Broken,
            "`{path}` names nothing the set holds, nor anything in a standard library module it lacks"
        );
    }
}

#[test]
fn links_resolve_to_documents_and_items() {
    let set = geometry::set("");
    let from = geometry_document();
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
    ];
    for (path, target) in cases {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Found(target),
            "`{path}`"
        );
    }
}

#[test]
fn a_page_resolves_only_absolutely() {
    let set = geometry::set("");
    let from = page(PageFamily::Introduction, "welcome");
    assert_eq!(set.resolve(&from, "double"), Resolution::Broken);
    assert_eq!(
        set.resolve(&from, "ext.geometry.double"),
        Resolution::Found(geometry_entry("double"))
    );
}

// -- Checking links --

#[test]
fn a_set_gives_each_target_with_what_links_to_it() {
    let uses = MarkdownSource::new(
        "uses",
        "the uses docs",
        r"# Uses

Uses [`ext.geometry.double`].

## `twice`

Like [`ext.geometry.double`], see [`ext.geometry`].
",
    );
    let input = DocSetInput::new()
        .with_extension(geometry::docs(""))
        .with_extension(ModuleMarkdown::new(uses));
    let set = DocSet::build(&input).expect("every link resolves");
    let references = set.references();
    let uses = DocumentId::Module {
        path: "ext.uses".to_string(),
    };
    let twice = Target::Entry {
        document: uses.clone(),
        path: "twice".to_string(),
    };
    let referencing = |target: &Target| {
        references
            .referenced_by(target)
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        referencing(&geometry_entry("double")),
        [Target::Document { document: uses }, twice.clone()],
        "`double` is linked to from the summary of `uses`, under no entry, and from its entry `twice`"
    );
    assert_eq!(
        referencing(&geometry_entry("units.half")),
        [geometry_entry("double")],
        "`units.half` is linked to from the entry `double`"
    );
    assert_eq!(
        referencing(&Target::Document {
            document: geometry_document()
        }),
        [twice],
        "the extension's document is linked to from the entry `twice`"
    );
    let into_extensions: Vec<&Target> = references
        .iter()
        .map(|(target, _)| target)
        .filter(|target| {
            target
                .document()
                .module()
                .is_some_and(|module| module.starts_with("ext."))
        })
        .collect();
    assert_eq!(
        into_extensions.len(),
        3,
        "nothing else in the extensions is linked to: {into_extensions:?}"
    );
}

#[test]
fn a_set_fails_on_each_broken_link() {
    let more = r"## Links

To [`nowhere`].
";
    let input = DocSetInput::new().with_extension(geometry::docs(more));
    let problems: Vec<_> = failures(DocSet::build(&input))
        .iter()
        .map(|failure| (failure.location.clone(), failure.problem.clone()))
        .collect();
    assert_eq!(
        problems,
        [(
            at(None),
            Problem::BrokenLink {
                path: "nowhere".to_string(),
                disambiguator: None,
            }
        )],
        "the set fails on the link"
    );
}

#[test]
fn a_set_admits_links_into_standard_library_modules_it_lacks() {
    let more = r"## Links

To [`std.math`], [`std.math.pi`], and [`std.fs.raed`].
";
    let set = DocSet::build(&DocSetInput::new().with_extension(geometry::docs(more))).expect(
        "links into standard library modules whose documentation the set lacks are not failures",
    );
    assert_eq!(
        set.resolve(&geometry_document(), "std.fs.raed"),
        Resolution::Unavailable,
        "the rest of the path is not checked where the module's documentation is lacking"
    );
}

#[test]
fn a_set_fails_on_links_into_extensions_it_lacks_and_standard_library_modules_that_do_not_exist() {
    let more = r"## Links

To [`ext.missing`], [`ext.missing.thing`], and [`std.maht.floor`].
";
    // The set holds no standard library module's documentation, yet a misspelled module's name is known to name nothing.
    let input = DocSetInput::new().with_extension(geometry::docs(more));
    let broken = |path: &str| {
        (
            at(None),
            Problem::BrokenLink {
                path: path.to_string(),
                disambiguator: None,
            },
        )
    };
    assert_eq!(
        problems(&failures(DocSet::build(&input))),
        [
            broken("ext.missing"),
            broken("ext.missing.thing"),
            broken("std.maht.floor"),
        ]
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
    let modules: Vec<&str> = set.modules().map(|(path, _)| path).collect();
    let mut expected: Vec<String> = stdlib
        .modules()
        .iter()
        .map(|module| format!("std.{}", module.name()))
        .collect();
    expected.sort();
    assert_eq!(
        modules, expected,
        "every standard library module is in the set, in path order"
    );
}
