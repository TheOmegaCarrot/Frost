//! A small extension, `ext.geometry`, to check documentation against, and its documentation.

use frostlang::{
    DocSetInput, Extension, FrostOpaque, MarkdownSource, ModuleMarkdown, Value, frost_fn,
};
use frostlang_doc::{DocError, DocSet, DocumentId, Failure, Location, Problem};

#[frost_fn]
fn double(n: i64) -> i64 {
    n * 2
}

#[frost_fn]
fn half(n: i64) -> i64 {
    n / 2
}

#[frost_fn]
fn ink() -> Value {
    Value::from("blue")
}

#[frost_fn]
fn extra() -> i64 {
    1
}

/// The payload of the Opaque item `origin`.
#[derive(Debug)]
struct Point;

impl FrostOpaque for Point {
    fn type_name() -> &'static str {
        "Point"
    }

    fn try_to_string(&self) -> Option<String> {
        None
    }
}

/// The extension: a function, a constant, an Opaque, a namespace, and a bundle, `pen`.
/// The function `extra` is there only `with_extra`.
pub(crate) fn extension(with_extra: bool) -> Extension {
    Extension::builder("geometry")
        .function(double_frost())
        .value("full_turn", Value::Int(360))
        .value("origin", Value::opaque(Point))
        .module("units", |units| units.function(half_frost()))
        .module("pen", |pen| pen.function(ink_frost()))
        .with_if(with_extra, |extension| extension.function(extra_frost()))
        .build()
}

/// The label of the documentation's origin, as failures name it.
pub(crate) const ORIGIN: &str = "the geometry docs";

/// Documentation of everything in the extension but `extra`, leaving the constant and the namespace undocumented.
/// The type `pen` comes last, so whatever follows, before a `##` heading, becomes part of it:
/// documentation appended to this should begin with one.
const COMPLETE: &str = r"# Geometry

Shapes and their measures.

## `double`

Twice a number, as [`units.half`] halves one.

```frost signature
geometry.double(n)
```

```frost
geometry.double(2)
#= {result: 4}
```

## `units.half`

Half a number.

```frost signature
geometry.units.half(n)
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

/// The documentation of the extension: everything but `extra`, followed by `more`.
pub(crate) fn docs(more: &str) -> ModuleMarkdown {
    ModuleMarkdown::new(MarkdownSource::new(
        "geometry",
        ORIGIN,
        format!("{COMPLETE}\n{more}"),
    ))
}

/// The set of the core's documentation and the extension's, everything but `extra` followed by `more`, without the standard library.
pub(crate) fn set(more: &str) -> DocSet {
    DocSet::build(&DocSetInput::new().with_extension(docs(more)))
        .unwrap_or_else(|error| panic!("the set builds: {error}"))
}

/// The failures of checking `docs(more)` against the extension without `extra`.
pub(crate) fn check(more: &str) -> Vec<Failure> {
    failures(frostlang_doc::check_extension(
        docs(more),
        [extension(false)],
    ))
}

/// The failures of a check expected to fail.
pub(crate) fn failures<T: std::fmt::Debug>(result: Result<T, DocError>) -> Vec<Failure> {
    match result {
        Ok(passed) => panic!("the check passes, giving {passed:?}, but should fail"),
        Err(error) => error.failures().to_vec(),
    }
}

/// The place in the extension's documentation at `item`, or at no item.
pub(crate) fn at(item: Option<&str>) -> Location {
    Location {
        document: DocumentId::Module {
            path: "ext.geometry".to_string(),
        },
        item: item.map(str::to_string),
    }
}

/// The location and problem of each of `failures`, which may be of any documentation:
/// [`problems`] is for the extension's alone.
pub(crate) fn located(failures: &[Failure]) -> Vec<(Location, Problem)> {
    failures
        .iter()
        .map(|failure| (failure.location.clone(), failure.problem.clone()))
        .collect()
}

/// The location and problem of each of `failures`, checking that each names the documentation's origin.
pub(crate) fn problems(failures: &[Failure]) -> Vec<(Location, Problem)> {
    failures
        .iter()
        .map(|failure| {
            assert_eq!(
                failure.origin.to_string(),
                ORIGIN,
                "the failure names its origin: {failure}"
            );
            (failure.location.clone(), failure.problem.clone())
        })
        .collect()
}
