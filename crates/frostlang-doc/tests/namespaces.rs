//! A module documented across several documents: its own, and one for each namespace documented on a page of its own.

use frostlang::stdlib::StdlibConfig;
use frostlang::{
    DocSetInput, Extension, ImporterBuilder, MarkdownSource, ModuleMarkdown, Stdlib, frost_fn,
};
use frostlang_doc::{
    DocError, DocSet, DocumentId, Location, Problem, Resolution, Target, check_extension,
    check_extension_with_importers,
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
fn split(own_more: &str, units_more: &str) -> ModuleMarkdown {
    ModuleMarkdown::new(MarkdownSource::new(
        "geometry",
        ORIGIN,
        format!("{OWN}\n{own_more}"),
    ))
    .with_namespace(units(units_more))
}

/// A set of the core's documentation, the complete standard library's, and `docs`, the extension's.
fn set_with_stdlib(docs: ModuleMarkdown) -> Result<DocSet, DocError> {
    let stdlib = Stdlib::complete(StdlibConfig::default());
    DocSet::build(&DocSetInput::new().with_stdlib(&stdlib).with_extension(docs))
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
    let checked = check_extension(split("", ""), [geometry::extension(false)]);
    assert_eq!(
        checked,
        Ok(()),
        "coverage, examples, and relative links span the module's documents"
    );
}

#[test]
fn links_name_what_any_of_a_module_s_documents_documents() {
    let set = set_with_stdlib(split("", "")).expect("the set builds");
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
    let set = set_with_stdlib(split("", "")).expect("the set builds");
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
        split("", more),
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
        split("", more),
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
    let docs = geometry::docs("").with_namespace(MarkdownSource::new(
        "geometry.nowhere",
        "the nowhere docs",
        r"# Nowhere

Nothing.
",
    ));
    let failures = failures(check_extension(docs, [geometry::extension(false)]));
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
        split(misplaced_half, ""),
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
        split("", misplaced_origin),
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
fn nested(own_more: &str, units_more: &str, metric_more: &str) -> ModuleMarkdown {
    split(own_more, units_more).with_namespace(MarkdownSource::new(
        "geometry.units.metric",
        "the metric docs",
        format!(
            r"# Metric

Metric units.

{metric_more}"
        ),
    ))
}

#[test]
fn an_entry_belongs_in_the_innermost_namespace_document_holding_it() {
    let failures = failures(set_with_stdlib(nested("", METER, "")));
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
    set_with_stdlib(nested("", "", METER))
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
        split("", by_module),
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
    let own = MarkdownSource::new(
        "geometry",
        ORIGIN,
        r"# Geometry

Shapes.
",
    );
    let docs = ModuleMarkdown::new(own).with_namespace(MarkdownSource::new(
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
    ));
    assert_eq!(
        check_extension(docs, [fixture]),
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
    set_with_stdlib(split(unitsx, "")).expect("`unitsx` belongs in the module's own document");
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
    set_with_stdlib(split("", meter))
        .expect("the type and its members are in the document of `units`");
}

#[test]
fn a_type_documented_in_two_documents_fails() {
    let shape = r"## `shape` {.type}

A shape.
";
    let failures = failures(check_extension(
        split(shape, shape),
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
        let docs = ModuleMarkdown::new(MarkdownSource::new("geometry", ORIGIN, OWN))
            .with_namespace(MarkdownSource::new(
                name,
                "the misnamed docs",
                r"# Misnamed

Misnamed.
",
            ));
        let failures = failures(set_with_stdlib(docs));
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
    let docs = ModuleMarkdown::new(MarkdownSource::new("geometry", ORIGIN, OWN))
        .with_namespace(units(""))
        .with_namespace(units(""));
    let failures = failures(set_with_stdlib(docs));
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
    let docs = ModuleMarkdown::new(MarkdownSource::new("geometry", ORIGIN, OWN))
        .with_namespace(units(misplaced_origin))
        .with_namespace(duplicate);
    let failures = failures(set_with_stdlib(docs));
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
fn atlas_docs() -> ModuleMarkdown {
    let own = MarkdownSource::new(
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
    );
    let maps = MarkdownSource::new(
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
    );
    ModuleMarkdown::new(own)
        .with_namespace(maps)
        .with_namespace(MarkdownSource::new("atlas.pins", "the pins docs", PINS))
}

#[test]
fn coverage_of_split_documentation_is_of_the_union_of_configurations() {
    let checked = check_extension(atlas_docs(), [atlas(false), atlas(true)]);
    assert_eq!(checked, Ok(()));
}

#[test]
fn split_documentation_checks_against_importers_the_caller_builds() {
    let importer = ImporterBuilder::new()
        .with_extension(atlas(true))
        .expect("an empty importer accepts any extension")
        .build();
    // The documentation links only among its own documents, so the input needs nothing beyond the core's.
    let checked = check_extension_with_importers(atlas_docs(), &DocSetInput::new(), [importer]);
    assert_eq!(checked, Ok(()));
}
