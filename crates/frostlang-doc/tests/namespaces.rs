//! A module documented across several documents: its own, and one for each namespace documented on a page of its own.

use frostlang::{Docs, Extension, ImporterBuilder, frost_fn};
use frostlang_doc::{
    DocSet, Document, Location, Problem, Resolution, Target, check, check_extension,
};

use crate::geometry::{self, ORIGIN, failures};

/// The extension's own document, leaving `units.half` to the document of `units`.
const OWN: &str = r"# Geometry

Shapes and their measures.

## `double`

Twice a number, as [`units.half`] halves one.

## `origin`

The origin.

## `pen` {.type}

A pen.

### `pen.ink`

The pen's ink.
";

/// The origin of the document of `units`, as failures name it.
const UNITS_ORIGIN: &str = "the units docs";

/// The document of `units`, documenting `units.half`, followed by `more`.
fn units(more: &str) -> Docs {
    let markdown = format!(
        r"# Units

Conversions, used by [`double`].

## `units.half`

Half a number.

```frost
geometry.units.half(4)
#= {{result: 2}}
```

{more}"
    );
    Docs::new("geometry.units", UNITS_ORIGIN, markdown)
}

/// The extension's documentation: its own document followed by `own_more`, and that of `units` followed by `units_more`.
fn split(own_more: &str, units_more: &str) -> Vec<Docs> {
    vec![
        Docs::new("geometry", ORIGIN, format!("{OWN}\n{own_more}")),
        units(units_more),
    ]
}

/// The document of `units`.
fn units_document() -> Document {
    Document::Namespace {
        module: "ext.geometry".to_string(),
        namespace: "units".to_string(),
    }
}

/// The extension's own document.
fn own_document() -> Document {
    Document::Module {
        path: "ext.geometry".to_string(),
    }
}

/// The place in `document` at `item`, or at no item.
fn at(document: Document, item: Option<&str>) -> Location {
    Location {
        document,
        item: item.map(str::to_string),
    }
}

/// The location and problem of each of `failures`.
fn problems(failures: &[frostlang_doc::Failure]) -> Vec<(Location, Problem)> {
    failures
        .iter()
        .map(|failure| (failure.location.clone(), failure.problem.clone()))
        .collect()
}

// -- Passing --

#[test]
fn split_documentation_passes() {
    let checked = check_extension(&split("", ""), [geometry::extension(false)]);
    assert_eq!(
        checked,
        Ok(()),
        "coverage, examples, and relative links span the module's documents"
    );
}

#[test]
fn links_name_what_any_of_a_module_s_documents_documents() {
    let set = DocSet::complete(&[split("", "")]).expect("the set assembles");
    let half = Target::Item {
        document: units_document(),
        path: "units.half".to_string(),
    };
    let units_page = Target::Document(units_document());
    let double = Target::Item {
        document: own_document(),
        path: "double".to_string(),
    };
    let cases = [
        (own_document(), "units.half", half.clone()),
        (own_document(), "units", units_page.clone()),
        (units_document(), "double", double),
        (units_document(), "units.half", half.clone()),
        (own_document(), "ext.geometry.units", units_page),
        (own_document(), "ext.geometry.units.half", half),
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
fn a_set_holds_each_namespace_document_with_its_module() {
    let set = DocSet::complete(&[split("", "")]).expect("the set assembles");
    let modules: Vec<_> = set.modules().collect();
    let [("ext.geometry", module)] = modules.as_slice() else {
        panic!("one module, not {modules:?}");
    };
    assert_eq!(module.own().title, "Geometry");
    let namespaces: Vec<(&str, &str)> = module
        .namespaces()
        .map(|(namespace, document)| (namespace, document.title.as_str()))
        .collect();
    assert_eq!(namespaces, [("units", "Units")]);
}

// -- Coverage across documents --

#[test]
fn an_entry_in_a_namespace_document_naming_nothing_fails_there() {
    let more = r"## `units.third`

A third of a number.
";
    let failures = failures(check_extension(
        &split("", more),
        [geometry::extension(false)],
    ));
    assert_eq!(
        problems(&failures),
        [(
            at(units_document(), Some("units.third")),
            Problem::NamesNothing
        )]
    );
}

#[test]
fn an_example_in_a_namespace_document_fails_there() {
    let more = r"```frost
geometry.units.half(4)
#= {result: 3}
```
";
    let failures = failures(check_extension(
        &split("", more),
        [geometry::extension(false)],
    ));
    let [failure] = failures.as_slice() else {
        panic!("one failure, not {failures:?}");
    };
    assert_eq!(failure.origin.to_string(), UNITS_ORIGIN);
    assert_eq!(failure.location, at(units_document(), Some("units.half")));
    assert!(
        matches!(failure.problem, Problem::FailedExample { ordinal: 2, .. }),
        "the second example of `units.half`: {failure}"
    );
}

#[test]
fn a_namespace_document_of_a_namespace_the_module_lacks_fails() {
    let mut docs = geometry::docs("");
    docs.push(Docs::new(
        "geometry.nowhere",
        "the nowhere docs",
        r"# Nowhere

Nothing.
",
    ));
    let failures = failures(check_extension(&docs, [geometry::extension(false)]));
    let nowhere = Document::Namespace {
        module: "ext.geometry".to_string(),
        namespace: "nowhere".to_string(),
    };
    assert_eq!(
        problems(&failures),
        [(at(nowhere, None), Problem::UnknownNamespace)]
    );
}

// -- Placement --

#[test]
fn an_entry_of_a_namespace_with_a_document_belongs_in_it() {
    let misplaced_half = r"## `units.half`

Half, in the wrong document.
";
    let half_failures = failures(check_extension(
        &split(misplaced_half, ""),
        [geometry::extension(false)],
    ));
    assert_eq!(
        problems(&half_failures),
        [(
            at(own_document(), Some("units.half")),
            Problem::MisplacedEntry {
                belongs_in: Some("units".to_string())
            }
        )],
        "an entry of `units` belongs in its document"
    );

    let misplaced_origin = r"## `origin`

The origin, in the document of a namespace it is not in.
";
    let origin_failures = failures(check_extension(
        &split("", misplaced_origin),
        [geometry::extension(false)],
    ));
    assert_eq!(
        problems(&origin_failures),
        [(
            at(units_document(), Some("origin")),
            Problem::MisplacedEntry { belongs_in: None }
        )],
        "an entry in no namespace with a document belongs in the module's own"
    );
}

#[test]
fn an_entry_belongs_in_the_innermost_namespace_document_holding_it() {
    let docs = [
        Docs::new("geometry", ORIGIN, OWN),
        units(""),
        Docs::new(
            "geometry.units.metric",
            "the metric docs",
            r"# Metric

Metric units.

## `units.half`

Misplaced: `units` documents it, but `units.metric` is no prefix of it.
",
        ),
    ];
    let failures = failures(DocSet::complete(&[docs.to_vec()]));
    let metric = Document::Namespace {
        module: "ext.geometry".to_string(),
        namespace: "units.metric".to_string(),
    };
    assert_eq!(
        problems(&failures),
        [(
            at(metric, Some("units.half")),
            Problem::MisplacedEntry {
                belongs_in: Some("units".to_string())
            }
        )]
    );
}

#[test]
fn a_type_documented_in_two_documents_fails() {
    let shape = r"## `shape` {.type}

A shape.
";
    let failures = failures(check_extension(
        &split(shape, shape),
        [geometry::extension(false)],
    ));
    assert_eq!(
        problems(&failures),
        [(
            at(units_document(), Some("shape")),
            Problem::DocumentedTwice
        )]
    );
}

// -- Naming --

#[test]
fn a_document_not_named_for_a_namespace_of_the_module_fails() {
    for name in ["units", "geo.units", "geometry.", "geometry.not-a-name"] {
        let docs = [
            Docs::new("geometry", ORIGIN, OWN),
            Docs::new(
                name,
                "the misnamed docs",
                r"# Misnamed

Misnamed.
",
            ),
        ];
        let failures = failures(DocSet::complete(&[docs.to_vec()]));
        let [failure] = failures.as_slice() else {
            panic!("one failure for `{name}`, not {failures:?}");
        };
        assert_eq!(
            (&failure.location, &failure.problem),
            (
                &at(own_document(), None),
                &Problem::MisnamedDocument {
                    module: "geometry".to_string()
                }
            ),
            "`{name}`"
        );
        assert_eq!(failure.origin.to_string(), "the misnamed docs");
    }
}

#[test]
fn two_documents_of_one_namespace_fail() {
    let docs = vec![Docs::new("geometry", ORIGIN, OWN), units(""), units("")];
    let failures = failures(DocSet::complete(&[docs]));
    assert_eq!(
        problems(&failures),
        [(at(units_document(), None), Problem::DuplicateDocument)]
    );
}

// -- A configuration lacking a namespace --

#[frost_fn]
fn find() -> i64 {
    0
}

/// `ext.atlas`, whose namespace `maps` is there only `with_maps`.
fn atlas(with_maps: bool) -> Extension {
    Extension::builder("atlas")
        .function(find_frost())
        .with_if(with_maps, |atlas| {
            atlas.module("maps", |maps| maps.function(find_frost()))
        })
        .build()
}

/// The documentation of `ext.atlas`, with a document for `maps`.
fn atlas_docs() -> Vec<Docs> {
    vec![
        Docs::new(
            "atlas",
            "the atlas docs",
            r"# Atlas

See [`maps`] and [`maps.find`].

## `find`

Finds.
",
        ),
        Docs::new(
            "atlas.maps",
            "the maps docs",
            r"# Maps

Maps.

## `maps.find`

Finds a map.
",
        ),
    ]
}

#[test]
fn coverage_of_split_documentation_is_of_the_union_of_configurations() {
    let checked = check_extension(&atlas_docs(), [atlas(false), atlas(true)]);
    assert_eq!(checked, Ok(()));
}

#[test]
fn a_set_from_a_configuration_drops_the_document_of_a_namespace_it_lacks() {
    let importer = ImporterBuilder::new()
        .with_extension(atlas(false).with_docs(atlas_docs()))
        .expect("an empty importer accepts any extension")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles");
    let modules: Vec<_> = set.modules().collect();
    let [("ext.atlas", module)] = modules.as_slice() else {
        panic!("one module, not {modules:?}");
    };
    assert_eq!(
        module.namespaces().count(),
        0,
        "the document of `maps` is dropped"
    );
    let from = Document::Module {
        path: "ext.atlas".to_string(),
    };
    for path in ["maps", "maps.find", "ext.atlas.maps", "ext.atlas.maps.find"] {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Unavailable,
            "`{path}` names what the configuration lacks"
        );
    }
    set.check_links()
        .expect("links to what the configuration lacks are not failures");
}

#[test]
fn a_set_from_a_configuration_keeps_the_document_of_a_namespace_it_has() {
    let importer = ImporterBuilder::new()
        .with_extension(atlas(true).with_docs(atlas_docs()))
        .expect("an empty importer accepts any extension")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles");
    let (_, module) = set.modules().next().expect("one module");
    let namespaces: Vec<&str> = module
        .namespaces()
        .map(|(namespace, _)| namespace)
        .collect();
    assert_eq!(namespaces, ["maps"]);
}

#[test]
fn a_module_checks_against_documentation_given_as_a_list() {
    // `check` takes the list as `Extension::with_docs` does: the module's own first.
    let importer = ImporterBuilder::new()
        .with_extension(atlas(true))
        .expect("an empty importer accepts any extension")
        .build();
    assert_eq!(check(&atlas_docs(), "ext.atlas", &[importer]), Ok(()));
}
