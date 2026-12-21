//! Assembling a `DocSet`, resolving links within it, and the references they make.

use frostlang::stdlib::StdlibConfig;
use frostlang::{HostComponent, ImporterBuilder, MarkdownSource, Stdlib, Value};
use frostlang_doc::{
    Block, DocSet, DocumentId, PageFamily, Problem, Resolution, ResolvedLink, Target, check_core,
};

use crate::geometry::{self, at, failures};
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

/// An entry for `extra`, which the configurations here leave out.
const EXTRA: &str = r"## `extra`

Not in this configuration.
";

/// A set assembled from a configuration of the extension without `extra`, documented with `more`.
fn configured(more: &str) -> DocSet {
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(geometry::docs(more)))
        .expect("an empty importer accepts any extension")
        .build();
    DocSet::from_importer(&importer).expect("the set assembles")
}

/// The path of every entry and the name of every type in `blocks`, at any depth, in order.
fn documented_paths<L>(blocks: &[Block<L>]) -> Vec<&str> {
    blocks
        .iter()
        .flat_map(|block| match block {
            Block::Entry { path, .. } => vec![path.as_str()],
            Block::Type { name, body, .. } => {
                let mut paths = vec![name.as_str()];
                paths.extend(documented_paths(body));
                paths
            }
            Block::Section { content, .. } => documented_paths(content),
            _ => Vec::new(),
        })
        .collect()
}

// -- Assembly --

#[test]
fn a_set_from_a_configuration_drops_entries_it_does_not_provide() {
    let docs = MarkdownSource::new(
        "geometry",
        geometry::ORIGIN,
        r"# Geometry

Shapes and their measures.

## `double`

Twice a number.

## `extra`

Not in this configuration.

## Grouped

### `units.half`

Half a number.

### `units.third`

Not in this configuration, under a section.

## `origin`

The origin.

## `pen` {.type}

A pen, a bundle the module holds.

### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```

### `pen.erase`

Not in the configuration's `pen`.

```frost signature
pen.erase()
```

## `shape` {.type}

A kind of value, not in the module.

### `shape.area`

Its area.

```frost signature
shape.area()
```
",
    );
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs([docs]))
        .expect("an empty importer accepts any extension")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles");
    let modules: Vec<_> = set.modules().collect();
    let [("ext.geometry", module)] = modules.as_slice() else {
        panic!("the one documented module is in the set, not {modules:?}");
    };
    assert_eq!(
        documented_paths(&module.own().body),
        [
            "double",
            "units.half",
            "origin",
            "pen",
            "pen.ink",
            "shape",
            "shape.area"
        ],
        "absent entries are dropped, under a section or a type in the module; types, and members of a type outside the module, stay"
    );
    let from = geometry_document();
    for path in ["extra", "units.third", "pen.erase"] {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Unavailable,
            "a link to the dropped `{path}`"
        );
    }
    assert_eq!(
        set.resolve(&from, "shape.area"),
        Resolution::Found(geometry_entry("shape.area"))
    );
}

#[test]
fn a_set_holds_the_core_documentation() {
    let set = DocSet::complete(&[]).expect("the core's documentation assembles");
    assert_eq!(set.globals().name, "globals");
    let names = |pages: &[frostlang_doc::Document<ResolvedLink>]| -> Vec<String> {
        pages.iter().map(|page| page.name.clone()).collect()
    };
    let core_names = |pages: &[MarkdownSource]| -> Vec<String> {
        pages.iter().map(|docs| docs.name().to_string()).collect()
    };
    assert_eq!(
        names(set.introduction()),
        core_names(frostlang::docs::introduction()),
        "the introduction's pages are the core's, in order"
    );
    assert_eq!(
        names(set.language()),
        core_names(frostlang::docs::language()),
        "the reference's pages are the core's, in order"
    );
}

#[test]
fn a_set_lists_its_documents_in_reading_order_with_their_content() {
    // Two extensions, given out of path order, one with documents for a namespace and one under it.
    let titled = |name: &'static str, title: &str| {
        MarkdownSource::new(name, "a test", format!("# {title}\n\nAbout {title}.\n"))
    };
    let zeta = vec![titled("zeta", "Zeta")];
    let alpha = vec![
        titled("alpha", "Alpha"),
        titled("alpha.beta.gamma", "Gamma"),
        titled("alpha.beta", "Beta"),
    ];
    let set = DocSet::complete(&[zeta, alpha]).expect("the set assembles");
    let documents: Vec<DocumentId> = set.documents().map(|(document, _)| document).collect();

    let core = std::iter::once(DocumentId::Globals)
        .chain(
            frostlang::docs::introduction()
                .iter()
                .map(|docs| page(PageFamily::Introduction, docs.name())),
        )
        .chain(
            frostlang::docs::language()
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
fn a_set_from_documentation_mounts_extensions_under_ext() {
    let set = DocSet::complete(&[geometry::docs("")]).expect("the set assembles");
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
    let failures = failures(DocSet::complete(&[vec![docs]]));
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
fn a_set_from_an_importer_leaves_out_its_undocumented_modules() {
    let bare = HostComponent::builder("bare")
        .value("answer", Value::Int(42))
        .build();
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(geometry::docs("")))
        .expect("an empty importer accepts any extension")
        .with_component(bare)
        .expect("the component's name is free")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles");
    let modules: Vec<&str> = set.modules().map(|(path, _)| path).collect();
    assert_eq!(
        modules,
        ["ext.geometry"],
        "only the documented module is in the set"
    );
}

// -- Resolution --

#[test]
fn a_link_to_a_dropped_entry_of_its_own_module_is_unavailable_not_a_namesake() {
    // The host component `extra` is linked to absolutely as `extra`, but the module means its own dropped entry.
    let component = HostComponent::builder("extra")
        .value("answer", Value::Int(42))
        .build()
        .with_docs([MarkdownSource::new(
            "extra",
            "the extra docs",
            r"# Extra

Data.
",
        )]);
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(geometry::docs(EXTRA)))
        .expect("an empty importer accepts any extension")
        .with_component(component)
        .expect("the component's name is free")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles");
    assert_eq!(
        set.resolve(&geometry_document(), "extra"),
        Resolution::Unavailable
    );
    let elsewhere = page(PageFamily::Language, "overview");
    assert_eq!(
        set.resolve(&elsewhere, "extra"),
        Resolution::Found(Target::Document {
            document: DocumentId::Module {
                path: "extra".to_string()
            }
        }),
        "from elsewhere, `extra` is the component"
    );
}

#[test]
fn links_to_what_a_configuration_leaves_out_are_unavailable() {
    let set = configured(EXTRA);
    let from = geometry_document();
    for path in [
        "extra",
        "ext.geometry.extra",
        "ext.missing",
        "ext.missing.thing",
        "std.math.pi",
    ] {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Unavailable,
            "`{path}` names something the configuration leaves out"
        );
    }
}

#[test]
fn links_to_nothing_in_a_configuration_are_broken() {
    let set = configured("");
    let from = geometry_document();
    for path in [
        "missing",
        "ext.geometry.missing",
        "elsewhere.thing",
        "lang.missing",
    ] {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Broken,
            "`{path}` names nothing, in this configuration or any"
        );
    }
}

#[test]
fn links_to_what_documentation_alone_lacks_are_broken() {
    let set = DocSet::complete(&[geometry::docs("")]).expect("the set assembles");
    let from = geometry_document();
    for path in ["ext.missing", "std.math.pi"] {
        assert_eq!(set.resolve(&from, path), Resolution::Broken, "`{path}`");
    }
}

#[test]
fn links_resolve_to_documents_and_items() {
    let set = DocSet::complete(&[geometry::docs("")]).expect("the set assembles");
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
    let set = DocSet::complete(&[geometry::docs("")]).expect("the set assembles");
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
    let set = DocSet::complete(&[geometry::docs(""), vec![uses]]).expect("every link resolves");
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
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(geometry::docs(more)))
        .expect("an empty importer accepts any extension")
        .build();
    let broken = [
        (
            "complete",
            failures(DocSet::complete(&[geometry::docs(more)])),
        ),
        (
            "from an importer",
            failures(DocSet::from_importer(&importer)),
        ),
    ];
    for (assembled, failures) in broken {
        let problems: Vec<_> = failures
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
            "a set assembled {assembled} fails on the link"
        );
    }
}

#[test]
fn a_set_from_a_configuration_admits_unavailable_links() {
    let more = r"## `extra`

Not here. See [`extra`] and [`ext.missing`].
";
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(geometry::docs(more)))
        .expect("an empty importer accepts any extension")
        .build();
    DocSet::from_importer(&importer)
        .expect("links to what the configuration leaves out are not failures");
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
    let stdlib = Stdlib::complete(StdlibConfig::default());
    for module in stdlib.modules() {
        assert_eq!(
            module.docs().first().map(MarkdownSource::name),
            Some(module.name()),
            "std.{} carries its own document first",
            module.name()
        );
    }
}

#[test]
fn a_complete_set_holds_every_standard_library_module() {
    let set = DocSet::complete(&[]).expect(
        "the core's and the standard library's documentation assemble, their links resolving",
    );
    assert_eq!(
        set.modules().count(),
        Stdlib::complete(StdlibConfig::default()).modules().len(),
        "every standard library module is in the set"
    );
}
