//! Disambiguators: `type@`, `item@`, and `global@` choosing among what a link's path may name.

use frostlang::stdlib::StdlibConfig;
use frostlang::{
    DocSetInput, Extension, HostComponent, ImporterBuilder, MarkdownSource, ModuleMarkdown, Stdlib,
    Value,
};
use frostlang_doc::{
    Candidate, Disambiguator, DocSet, DocumentId, Location, PageFamily, Problem, Resolution,
    Target, check_extension, check_extension_with_importers,
};

use crate::geometry::{self, ORIGIN, at, failures, problems};
use crate::helpers;

/// A type of the extension's own name as its Function `double`.
const DOUBLE_TYPE: &str = r"## `double` {.type}

What doubling gives.
";

fn own_document() -> DocumentId {
    DocumentId::Module {
        path: "ext.geometry".to_string(),
    }
}

fn units_document() -> DocumentId {
    DocumentId::Namespace {
        module: "ext.geometry".to_string(),
        namespace: "units".to_string(),
    }
}

fn entry(path: &str) -> Target {
    Target::Entry {
        document: own_document(),
        path: path.to_string(),
    }
}

fn of_type(name: &str) -> Target {
    Target::Type {
        document: own_document(),
        name: name.to_string(),
    }
}

/// A page about the language, from which links resolve only absolutely.
fn a_page() -> DocumentId {
    helpers::page(PageFamily::Language, "overview")
}

/// A set of the extension documented by `docs`.
fn set_of(docs: ModuleMarkdown) -> DocSet {
    DocSet::build(&DocSetInput::new().with_extension(docs)).expect("the set builds")
}

/// The extension documented with `units` in a document of its own and, in its own document, a type `units` too, then `more`.
fn units_namespace_and_type(more: &str) -> ModuleMarkdown {
    let own = format!(
        r"# Geometry

Shapes and their measures.

## `double`

Twice a number.

```frost signature
geometry.double(n)
```

## `origin`

The origin.

## `pen` {{.type}}

A pen.

### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```

## `units` {{.type}}

A unit of measure.

{more}"
    );
    let units = r"# Units

Conversions.

## `units.half`

Half a number.

```frost signature
units.half(n)
```
";
    ModuleMarkdown::new(MarkdownSource::new("geometry", ORIGIN, own))
        .with_namespace(MarkdownSource::new("geometry.units", ORIGIN, units))
}

/// Checks that `resolution` is ambiguous among exactly `expected`, in any order.
fn assert_ambiguous(resolution: Resolution, expected: &[Target], context: &str) {
    let Resolution::Ambiguous(targets) = resolution else {
        panic!("{context}: ambiguous among {expected:?}, not {resolution:?}");
    };
    assert_eq!(targets.len(), expected.len(), "{context}: {targets:?}");
    for target in expected {
        assert!(
            targets.contains(target),
            "{context}: {target:?} among {targets:?}"
        );
    }
}

/// Checks that `problem` is an ambiguous link to `path`, with `disambiguator`, among exactly `expected`, in any order.
fn assert_ambiguous_link(
    problem: &Problem,
    path: &str,
    disambiguator: Option<Disambiguator>,
    expected: &[Candidate],
) {
    let Problem::AmbiguousLink {
        path: link_path,
        disambiguator: link_disambiguator,
        candidates,
    } = problem
    else {
        panic!("an ambiguous link, not {problem:?}");
    };
    assert_eq!(
        (link_path.as_str(), *link_disambiguator),
        (path, disambiguator),
        "the link as written"
    );
    assert_eq!(candidates.len(), expected.len(), "{candidates:?}");
    for candidate in expected {
        assert!(
            candidates.contains(candidate),
            "{candidate:?} among {candidates:?}"
        );
    }
}

// -- Resolution --

#[test]
fn a_bare_path_naming_an_entry_and_a_type_is_ambiguous() {
    let set = geometry::set(DOUBLE_TYPE);
    let both = [entry("double"), of_type("double")];
    assert_ambiguous(
        set.resolve(&own_document(), "double"),
        &both,
        "relative to the module",
    );
    assert_ambiguous(
        set.resolve(&a_page(), "ext.geometry.double"),
        &both,
        "absolutely",
    );
}

#[test]
fn a_disambiguator_chooses_a_type_or_an_item() {
    let set = geometry::set(DOUBLE_TYPE);
    let cases = [
        (own_document(), "type@double", of_type("double")),
        (own_document(), "item@double", entry("double")),
        (a_page(), "type@ext.geometry.double", of_type("double")),
        (a_page(), "item@ext.geometry.double", entry("double")),
    ];
    for (from, path, target) in cases {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Found(target),
            "`{path}` from {from}"
        );
    }
}

#[test]
fn a_disambiguator_chooses_a_namespace_s_document_or_a_type_of_its_name() {
    // As `ext.formats` has a namespace `u64`, with a document of its own, and a type `u64`.
    let set = set_of(units_namespace_and_type(""));
    let namespace = Target::Document {
        document: units_document(),
    };
    let both = [namespace.clone(), of_type("units")];
    for from in [own_document(), units_document()] {
        assert_ambiguous(set.resolve(&from, "units"), &both, &format!("from {from}"));
        assert_eq!(
            set.resolve(&from, "item@units"),
            Resolution::Found(namespace.clone()),
            "from {from}"
        );
        assert_eq!(
            set.resolve(&from, "type@units"),
            Resolution::Found(of_type("units")),
            "from {from}"
        );
    }
    assert_ambiguous(
        set.resolve(&a_page(), "ext.geometry.units"),
        &both,
        "absolutely",
    );
    assert_eq!(
        set.resolve(&a_page(), "item@ext.geometry.units"),
        Resolution::Found(namespace)
    );
}

#[test]
fn a_disambiguator_may_prefix_any_path_it_admits() {
    // Needed only where a path is ambiguous, a disambiguator is welcome anywhere, but must fit what the path names.
    let set = geometry::set("");
    let cases = [
        ("item@units.half", Resolution::Found(entry("units.half"))),
        ("type@pen", Resolution::Found(of_type("pen"))),
        (
            "item@ext.geometry",
            Resolution::Found(Target::Document {
                document: own_document(),
            }),
        ),
        ("type@units.half", Resolution::Broken),
        ("item@pen", Resolution::Broken),
    ];
    for (path, expected) in cases {
        assert_eq!(set.resolve(&own_document(), path), expected, "`{path}`");
    }
}

#[test]
fn a_path_whose_at_sign_follows_no_disambiguator_is_broken() {
    let set = geometry::set("");
    assert_eq!(
        set.resolve(&own_document(), "kind@double"),
        Resolution::Broken
    );
}

#[test]
fn global_reaches_a_global_that_a_module_entry_shadows() {
    // `tools` documents a constant named as the global `print`.
    let docs = ModuleMarkdown::new(MarkdownSource::new(
        "tools",
        "the tools docs",
        r"# Tools

Tools.

## `print`

A constant.
",
    ));
    let set = DocSet::build(&DocSetInput::new().with_component(docs)).expect("the set builds");
    let tools = DocumentId::Module {
        path: "tools".to_string(),
    };
    let global_print = Target::Entry {
        document: DocumentId::Globals,
        path: "print".to_string(),
    };
    assert_eq!(
        set.resolve(&tools, "print"),
        Resolution::Found(Target::Entry {
            document: tools.clone(),
            path: "print".to_string(),
        }),
        "a bare name resolves relative to its module first"
    );
    assert_eq!(
        set.resolve(&tools, "global@print"),
        Resolution::Found(global_print.clone())
    );
    assert_eq!(
        set.resolve(&a_page(), "global@print"),
        Resolution::Found(global_print)
    );
    assert_eq!(
        set.resolve(&tools, "global@tools"),
        Resolution::Broken,
        "only a global"
    );
}

/// Documentation following the extension's: a section linking to each of `links`.
fn links_section(links: &[&str]) -> String {
    links
        .iter()
        .fold(String::from("## Links\n\n"), |more, link| {
            more + &format!("To [`{link}`].\n\n")
        })
}

#[test]
fn a_disambiguated_link_into_a_standard_library_module_the_set_lacks_is_unavailable() {
    // The set documents no standard library module.
    let links = ["item@std.math.floor", "type@std.random.rng"];
    let set = geometry::set(&links_section(&links));
    for link in links {
        assert_eq!(
            set.resolve(&own_document(), link),
            Resolution::Unavailable,
            "`{link}`, written in a set that builds, is unavailable as a bare path into the module would be"
        );
    }
}

#[test]
fn a_disambiguated_link_into_an_extension_the_set_lacks_is_broken() {
    // The set documents no extension but the geometry one.
    let input = DocSetInput::new().with_extension(geometry::docs(&links_section(&[
        "item@ext.missing.thing",
        "type@ext.missing.thing",
    ])));
    let broken = |disambiguator| {
        (
            at(None),
            Problem::BrokenLink {
                path: "ext.missing.thing".to_string(),
                disambiguator: Some(disambiguator),
            },
        )
    };
    assert_eq!(
        problems(&failures(DocSet::build(&input))),
        [broken(Disambiguator::Item), broken(Disambiguator::Type)],
        "a disambiguated link into an extension resolves to nothing, as a bare path into it would"
    );
}

// -- Checking --

#[test]
fn an_ambiguous_link_fails_naming_the_disambiguator_reaching_each_target() {
    let more = format!(
        r"{DOUBLE_TYPE}
## Links

To [`double`].
"
    );
    let failures = geometry::check(&more);
    let [(location, problem)] = problems(&failures).try_into().unwrap_or_else(|problems| {
        panic!("one failure, not {problems:?}");
    });
    assert_eq!(location, at(None));
    assert_ambiguous_link(
        &problem,
        "double",
        None,
        &[
            Candidate {
                target: entry("double"),
                disambiguators: vec![Disambiguator::Item],
            },
            Candidate {
                target: of_type("double"),
                disambiguators: vec![Disambiguator::Type],
            },
        ],
    );
}

#[test]
fn a_link_to_a_namespace_and_a_type_of_one_name_fails_naming_the_disambiguator_reaching_each() {
    let failures = failures(check_extension(
        units_namespace_and_type(
            r"## Links

To [`units`].
",
        ),
        [geometry::extension(false)],
    ));
    let [(location, problem)] = problems(&failures).try_into().unwrap_or_else(|problems| {
        panic!("one failure, not {problems:?}");
    });
    assert_eq!(location, at(None));
    assert_ambiguous_link(
        &problem,
        "units",
        None,
        &[
            Candidate {
                target: Target::Document {
                    document: units_document(),
                },
                disambiguators: vec![Disambiguator::Item],
            },
            Candidate {
                target: of_type("units"),
                disambiguators: vec![Disambiguator::Type],
            },
        ],
    );
}

#[test]
fn a_failing_disambiguated_link_is_reported_as_written() {
    let failures = geometry::check(
        r"## Links

To [`type@units.half`].
",
    );
    let [(_, problem)] = problems(&failures).try_into().unwrap_or_else(|problems| {
        panic!("one failure, not {problems:?}");
    });
    assert_eq!(
        problem,
        Problem::BrokenLink {
            path: "units.half".to_string(),
            disambiguator: Some(Disambiguator::Type),
        }
    );
    assert_eq!(
        problem.to_string(),
        "the link to `type@units.half` resolves to nothing"
    );
}

#[test]
fn a_disambiguated_link_may_stay_ambiguous() {
    // A host component `map`, beside the global `map`: both items, so `item@` keeps both.
    let map = HostComponent::builder("map")
        .value("answer", Value::Int(42))
        .build();
    let map_docs = ModuleMarkdown::new(MarkdownSource::new(
        "map",
        "the map docs",
        r"# Map

A component named like a global.

## `answer`

A constant.
",
    ));
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .with_component(map)
        .expect("the component's name is free")
        .build();
    let docs = geometry::docs(
        r"## Links

To [`item@map`].
",
    );
    let input = DocSetInput::new()
        .with_stdlib(&Stdlib::complete(StdlibConfig::default()))
        .with_component(map_docs);
    let failures = failures(check_extension_with_importers(docs, &input, [importer]));
    let [(_, problem)] = problems(&failures).try_into().unwrap_or_else(|problems| {
        panic!("one failure, not {problems:?}");
    });
    assert_ambiguous_link(
        &problem,
        "map",
        Some(Disambiguator::Item),
        &[
            Candidate {
                target: Target::Entry {
                    document: DocumentId::Globals,
                    path: "map".to_string(),
                },
                disambiguators: vec![Disambiguator::Global],
            },
            Candidate {
                target: Target::Document {
                    document: DocumentId::Module {
                        path: "map".to_string(),
                    },
                },
                disambiguators: Vec::new(),
            },
        ],
    );
}

#[test]
fn disambiguated_links_pass() {
    let more = format!(
        r"{DOUBLE_TYPE}
## Links

To [`type@double`], [`item@double`], and [`global@print`].
"
    );
    let checked = check_extension(geometry::docs(&more), [geometry::extension(false)]);
    assert_eq!(checked, Ok(()));
}

#[test]
fn an_entry_for_a_namespace_with_a_document_of_its_own_fails() {
    // With both, `item@units` would have two candidates.
    let own = MarkdownSource::new(
        "geometry",
        ORIGIN,
        r"# Geometry

Shapes and their measures.

## `double`

Twice a number.

## `units` {.namespace}

Conversions.

## `origin`

The origin.

## `pen` {.type}

A pen.

### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```
",
    );
    let units = MarkdownSource::new(
        "geometry.units",
        ORIGIN,
        r"# Units

Conversions.

## `units.half`

Half a number.
",
    );
    let docs = ModuleMarkdown::new(own).with_namespace(units);
    let failures = failures(check_extension(docs, [geometry::extension(false)]));
    assert_eq!(
        problems(&failures),
        [(at(Some("units")), Problem::EntryForDocumentedNamespace)]
    );
}

#[test]
fn a_type_s_member_at_the_path_of_a_namespace_with_a_document_of_its_own_fails() {
    // The type `pen`'s member `pen.ink` is also the namespace `pen.ink`, documented in a document of its own:
    // with both, `item@pen.ink` would have two candidates.
    let extension = Extension::builder("probe")
        .module("pen", |pen| {
            pen.module("ink", |ink| ink.value("color", Value::from("blue")))
        })
        .build();
    let own = MarkdownSource::new(
        "probe",
        ORIGIN,
        r"# Probe

Pens.

## `pen` {.type}

A pen.

### `pen.ink`

Its ink.

```frost signature
pen.ink()
```
",
    );
    let ink = MarkdownSource::new(
        "probe.pen.ink",
        ORIGIN,
        r"# Ink

Ink.
",
    );
    let docs = ModuleMarkdown::new(own).with_namespace(ink);
    let failures = failures(check_extension(docs, [extension]));
    let member = Location {
        document: DocumentId::Module {
            path: "ext.probe".to_string(),
        },
        item: Some("pen.ink".to_string()),
    };
    assert_eq!(
        problems(&failures),
        [(member, Problem::EntryForDocumentedNamespace)]
    );
}

#[test]
fn a_type_documented_twice_fails_once_not_again_for_each_member() {
    let units = MarkdownSource::new(
        "geometry.units",
        ORIGIN,
        r"# Units

Conversions.

## `units.half`

Half a number.

## `pen` {.type}

A pen, again.

### `pen.ink`

The pen's ink, again.

```frost signature
pen.ink()
```
",
    );
    let docs =
        ModuleMarkdown::new(units_namespace_and_type("").own().clone()).with_namespace(units);
    let failures = failures(check_extension(docs, [geometry::extension(false)]));
    let again = Location {
        document: units_document(),
        item: Some("pen".to_string()),
    };
    assert_eq!(problems(&failures), [(again, Problem::DocumentedTwice)]);
}

#[test]
fn a_type_s_member_and_an_entry_of_one_path_in_two_documents_fail() {
    // The type `pen`'s member `pen.ink` in the own document, and an entry `pen.ink` in the document of the namespace `pen`:
    // with both, `item@pen.ink` would have two candidates.
    let pen = MarkdownSource::new(
        "geometry.pen",
        ORIGIN,
        r"# Pen

The pen's namespace.

## `pen.ink`

The pen's ink, again.
",
    );
    let docs = geometry::docs("").with_namespace(pen);
    let failures = failures(check_extension(docs, [geometry::extension(false)]));
    let pen_document = Location {
        document: DocumentId::Namespace {
            module: "ext.geometry".to_string(),
            namespace: "pen".to_string(),
        },
        item: Some("pen.ink".to_string()),
    };
    assert_eq!(
        problems(&failures),
        [(pen_document, Problem::DocumentedTwice)]
    );
}

// -- Rendering --

#[test]
fn the_book_links_a_disambiguated_link_to_its_target_showing_the_bare_path() {
    let more = format!(
        r"{DOUBLE_TYPE}
## Links

To [`type@double`] and [`item@double`].
"
    );
    let book = frostlang_doc::mdbook::render(&geometry::set(&more), "Geometry", "geometry");
    let page = page(&book, "src/ext/geometry.md");
    assert!(
        page.contains("To [`double`](#type.double) and [`double`](#item.double)."),
        "{page}"
    );
}

#[test]
fn the_book_links_item_to_a_namespace_s_own_page() {
    let docs = units_namespace_and_type(
        r"## Links

To [`item@units`] and [`type@units`].
",
    );
    let book = frostlang_doc::mdbook::render(&set_of(docs), "Geometry", "geometry");
    let page = page(&book, "src/ext/geometry.md");
    assert!(
        page.contains("To [`units`](geometry/units.md) and [`units`](#type.units)."),
        "{page}"
    );
}

/// The text of the book's file at `path`.
fn page<'a>(book: &'a frostlang_doc::mdbook::Book, path: &str) -> &'a str {
    book.files()
        .find_map(|(file, text)| (file == path).then_some(text))
        .unwrap_or_else(|| panic!("the book has {path}"))
}
