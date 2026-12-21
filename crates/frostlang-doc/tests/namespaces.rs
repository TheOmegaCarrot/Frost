//! A module documented across several documents: its own, and one for each namespace documented on a page of its own.

use frostlang::{Extension, ImporterBuilder, MarkdownSource, frost_fn};
use frostlang_doc::{
    DocSet, DocumentId, Location, Problem, Resolution, Target, check, check_extension,
};

use crate::geometry::{self, ORIGIN, failures};

/// The extension's own document, leaving `units.half` to the document of `units`.
const OWN: &str = r"# Geometry

Shapes and their measures.

## `double`

Twice a number, as [`units.half`] halves one.

```frost signature
geometry.double(n)
```

## `origin`

The origin.

## `pen` {.type}

A pen.

### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```
";

/// The origin of the document of `units`, as failures name it.
const UNITS_ORIGIN: &str = "the units docs";

/// The document of `units`, documenting `units.half`, followed by `more`.
fn units(more: &str) -> MarkdownSource {
    let markdown = format!(
        r"# Units

Conversions, used by [`double`].

## `units.half`

Half a number.

```frost signature
units.half(n)
```

```frost
units.half(4)
#= {{result: 2}}
```

{more}"
    );
    MarkdownSource::new("geometry.units", UNITS_ORIGIN, markdown)
}

/// The extension's documentation: its own document followed by `own_more`, and that of `units` followed by `units_more`.
fn split(own_more: &str, units_more: &str) -> Vec<MarkdownSource> {
    vec![
        MarkdownSource::new("geometry", ORIGIN, format!("{OWN}\n{own_more}")),
        units(units_more),
    ]
}

/// The document of `units`.
fn units_document() -> DocumentId {
    DocumentId::Namespace {
        module: "ext.geometry".to_string(),
        namespace: "units".to_string(),
    }
}

/// The extension's own document.
fn own_document() -> DocumentId {
    DocumentId::Module {
        path: "ext.geometry".to_string(),
    }
}

/// The place in `document` at `item`, or at no item.
fn at(document: DocumentId, item: Option<&str>) -> Location {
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
    let half = Target::Entry {
        document: units_document(),
        path: "units.half".to_string(),
    };
    let units_page = Target::Document {
        document: units_document(),
    };
    let double = Target::Entry {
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
    let extensions: Vec<_> = set
        .modules()
        .filter(|(path, _)| path.starts_with("ext."))
        .collect();
    let [("ext.geometry", module)] = extensions.as_slice() else {
        panic!("one extension, not {extensions:?}");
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
units.half(4)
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
    docs.push(MarkdownSource::new(
        "geometry.nowhere",
        "the nowhere docs",
        r"# Nowhere

Nothing.
",
    ));
    let failures = failures(check_extension(&docs, [geometry::extension(false)]));
    let nowhere = DocumentId::Namespace {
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

/// An entry for `units.metric.meter`.
const METER: &str = r"## `units.metric.meter`

A meter.
";

/// The extension's documentation with documents for `units` and `units.metric`,
/// each followed by `units_more` and `metric_more`, and its own by `own_more`.
fn nested(own_more: &str, units_more: &str, metric_more: &str) -> Vec<MarkdownSource> {
    let mut docs = split(own_more, units_more);
    docs.push(MarkdownSource::new(
        "geometry.units.metric",
        "the metric docs",
        format!(
            r"# Metric

Metric units.

{metric_more}"
        ),
    ));
    docs
}

#[test]
fn an_entry_belongs_in_the_innermost_namespace_document_holding_it() {
    let failures = failures(DocSet::complete(&[nested("", METER, "")]));
    assert_eq!(
        problems(&failures),
        [(
            at(units_document(), Some("units.metric.meter")),
            Problem::MisplacedEntry {
                belongs_in: Some("units.metric".to_string())
            }
        )],
        "`units` holds the entry, but `units.metric` holds it more closely"
    );
    DocSet::complete(&[nested("", "", METER)])
        .expect("the entry is in the document of the innermost namespace holding it");
}

#[test]
fn a_namespace_document_s_examples_have_the_namespace_bound_by_its_own_name() {
    // As a script importing `ext.geometry.units` would: by `units`, and not the module, by `geometry`.
    let by_module = r"```frost
geometry.double(2)
#= {result: 4}
```
";
    let failures = failures(check_extension(
        &split("", by_module),
        [geometry::extension(false)],
    ));
    let [failure] = failures.as_slice() else {
        panic!("one failure, not {failures:?}");
    };
    assert!(
        matches!(&failure.problem, Problem::FailedExample { ordinal: 2, reasons } if reasons.iter().any(|r| r.contains("geometry"))),
        "the module's own name is not bound in a namespace's document: {failure}"
    );
}

#[frost_fn]
fn half(n: i64) -> i64 {
    n / 2
}

#[test]
fn a_nested_namespace_document_s_examples_have_it_bound_by_its_last_segment() {
    let fixture = Extension::builder("geometry")
        .module("units", |units| {
            units.module("metric", |metric| metric.function(half_frost()))
        })
        .build();
    let docs = vec![
        MarkdownSource::new("geometry", ORIGIN, "# Geometry\n\nShapes.\n"),
        MarkdownSource::new(
            "geometry.units.metric",
            "the metric docs",
            r"# Metric

Metric units.

## `units.metric.half`

Half a number.

```frost signature
metric.half(n)
```

```frost
metric.half(4)
#= {result: 2}
```
",
        ),
    ];
    assert_eq!(
        check_extension(&docs, [fixture]),
        Ok(()),
        "`ext.geometry.units.metric` is bound as `metric`"
    );
}

#[test]
fn a_namespace_holds_only_paths_beneath_it() {
    // `unitsx` begins with `units`, but is no path within it.
    let unitsx = r"## `unitsx`

Not in `units`.
";
    DocSet::complete(&[split(unitsx, "")]).expect("`unitsx` belongs in the module's own document");
}

#[test]
fn a_type_with_members_may_be_documented_in_a_namespace_document() {
    // A kind of value the namespace's functions make: its members go with it, not by their own paths.
    let meter = r"## `meter` {.type}

A length.

### `meter.length`

Its length.

```frost signature
meter.length()
```
";
    DocSet::complete(&[split("", meter)])
        .expect("the type and its members are in the document of `units`");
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
            MarkdownSource::new("geometry", ORIGIN, OWN),
            MarkdownSource::new(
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
    let docs = vec![
        MarkdownSource::new("geometry", ORIGIN, OWN),
        units(""),
        units(""),
    ];
    let failures = failures(DocSet::complete(&[docs]));
    assert_eq!(
        problems(&failures),
        [(at(units_document(), None), Problem::DuplicateDocument)]
    );
}

#[test]
fn failures_in_the_first_of_two_documents_of_a_namespace_name_its_origin() {
    let misplaced_origin = r"## `origin`

The origin, in the wrong document.
";
    let duplicate = MarkdownSource::new(
        "geometry.units",
        "the duplicate docs",
        r"# Units

Again.
",
    );
    let docs = vec![
        MarkdownSource::new("geometry", ORIGIN, OWN),
        units(misplaced_origin),
        duplicate,
    ];
    let failures = failures(DocSet::complete(&[docs]));
    let origins: Vec<(String, Problem)> = failures
        .iter()
        .map(|failure| (failure.origin.to_string(), failure.problem.clone()))
        .collect();
    assert_eq!(
        origins,
        [
            ("the duplicate docs".to_string(), Problem::DuplicateDocument),
            (
                UNITS_ORIGIN.to_string(),
                Problem::MisplacedEntry { belongs_in: None }
            ),
        ],
        "the misplaced entry is in the first document, the one read"
    );
}

#[test]
fn documents_beginning_with_a_namespace_s_fail() {
    let docs = vec![units(""), MarkdownSource::new("geometry", ORIGIN, OWN)];
    let failures = failures(DocSet::complete(&[docs]));
    let [failure] = failures.as_slice() else {
        panic!("one failure, not {failures:?}");
    };
    assert_eq!(failure.problem, Problem::OwnDocumentNotFirst);
    assert_eq!(
        failure.origin.to_string(),
        UNITS_ORIGIN,
        "the failure names the document out of place"
    );
}

// -- A configuration lacking a namespace --

#[frost_fn]
fn find() -> i64 {
    0
}

#[frost_fn]
fn rare() -> i64 {
    0
}

/// `ext.atlas`, with the namespaces `maps` and `pins`.
/// `maps`, and the function `pins.rare`, are there only `with_maps`.
fn atlas(with_maps: bool) -> Extension {
    Extension::builder("atlas")
        .function(find_frost())
        .with_if(with_maps, |atlas| {
            atlas.module("maps", |maps| maps.function(find_frost()))
        })
        .module("pins", |pins| {
            pins.function(find_frost())
                .with_if(with_maps, |pins| pins.function(rare_frost()))
        })
        .build()
}

/// The document of `pins`, linking to `maps.find` and documenting `pins.rare`.
const PINS: &str = r"# Pins

Pins, placed with [`maps.find`].

## `pins.find`

Finds a pin.

```frost signature
pins.find()
```

## `pins.rare`

Present only with `maps`.

```frost signature
pins.rare()
```
";

/// The documentation of `ext.atlas`, with documents for `maps` and `pins`.
fn atlas_docs() -> Vec<MarkdownSource> {
    vec![
        MarkdownSource::new(
            "atlas",
            "the atlas docs",
            r"# Atlas

See [`maps`] and [`maps.find`].

## `find`

Finds.

```frost signature
atlas.find()
```
",
        ),
        MarkdownSource::new(
            "atlas.maps",
            "the maps docs",
            r"# Maps

Maps.

## `maps.find`

Finds a map.

```frost signature
maps.find()
```
",
        ),
        MarkdownSource::new("atlas.pins", "the pins docs", PINS),
    ]
}

/// The document of the namespace `namespace` of `ext.atlas`.
fn atlas_namespace(namespace: &str) -> DocumentId {
    DocumentId::Namespace {
        module: "ext.atlas".to_string(),
        namespace: namespace.to_string(),
    }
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
    let set = DocSet::from_importer(&importer)
        .expect("the set assembles: links to what the configuration lacks are not failures");
    let modules: Vec<_> = set.modules().collect();
    let [("ext.atlas", module)] = modules.as_slice() else {
        panic!("one module, not {modules:?}");
    };
    let namespaces: Vec<&str> = module
        .namespaces()
        .map(|(namespace, _)| namespace)
        .collect();
    assert_eq!(
        namespaces,
        ["pins"],
        "the document of `maps` is dropped, and that of `pins` kept"
    );
    let from = DocumentId::Module {
        path: "ext.atlas".to_string(),
    };
    let lacked = [
        "maps",
        "maps.find",
        "pins.rare",
        "ext.atlas.maps",
        "ext.atlas.maps.find",
        "ext.atlas.pins.rare",
    ];
    for path in lacked {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Unavailable,
            "`{path}` names what the configuration lacks"
        );
    }
    assert_eq!(
        set.resolve(&atlas_namespace("pins"), "maps.find"),
        Resolution::Unavailable,
        "a link from a kept namespace document into a dropped one is unavailable"
    );
}

#[test]
fn a_set_from_a_configuration_drops_absent_entries_from_a_kept_namespace_document() {
    let importer = ImporterBuilder::new()
        .with_extension(atlas(false).with_docs(atlas_docs()))
        .expect("an empty importer accepts any extension")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles");
    let (_, module) = set.modules().next().expect("one module");
    let (_, pins) = module
        .namespaces()
        .find(|(namespace, _)| *namespace == "pins")
        .expect("the document of `pins` is kept");
    let entries: Vec<&str> = pins
        .body
        .iter()
        .filter_map(|block| match block {
            frostlang_doc::Block::Entry { path, .. } => Some(path.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(entries, ["pins.find"], "`pins.rare` is dropped");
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
    assert_eq!(namespaces, ["maps", "pins"]);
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
