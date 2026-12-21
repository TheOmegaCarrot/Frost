//! Checking a module's documentation against the module: coverage, examples, and links.

use std::sync::Arc;

use frostlang::docs::MarkdownOrigin;
use frostlang::stdlib::StdlibConfig;
use frostlang::{
    HostComponent, Importer, ImporterBuilder, MarkdownSource, Stdlib, Value, frost_fn,
};
use frostlang_doc::{
    Candidate, Disambiguator, DocSet, DocumentId, Failure, IngestError, Location, PageFamily,
    Problem, Resolution, Target, check, check_extension,
};

use crate::geometry::{self, ORIGIN, at, failures, problems};
use crate::helpers::page;

// -- Passing --

#[test]
fn complete_documentation_passes() {
    // Every Function and Opaque has an entry; the constant `full_turn` and the namespace `units` need none.
    let checked = check_extension(&geometry::docs(""), [geometry::extension(false)]);
    assert_eq!(checked, Ok(()), "complete documentation passes");
}

#[test]
fn a_namespace_and_a_constant_may_have_entries() {
    let more = r"## `units` {.namespace}

Conversions.

## `full_turn`

The degrees in a turn.
";
    let checked = check_extension(&geometry::docs(more), [geometry::extension(false)]);
    assert_eq!(checked, Ok(()));
}

#[test]
fn the_members_of_a_type_not_named_like_a_namespace_are_not_checked_for_coverage() {
    // `shape` is a kind of value, not an item of the module: its members name nothing in the module, and pass.
    let more = r"## `shape` {.type}

A shape.

### `shape.area`

Its area.

```frost signature
shape.area()
```
";
    let checked = check_extension(&geometry::docs(more), [geometry::extension(false)]);
    assert_eq!(checked, Ok(()));
}

// -- Coverage --

#[test]
fn an_undocumented_function_or_opaque_fails() {
    let docs = MarkdownSource::new(
        "geometry",
        ORIGIN,
        r"# Geometry

Shapes and their measures.

## `pen` {.type}

A pen.

### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```
",
    );
    let failures = failures(check_extension(&[docs], [geometry::extension(false)]));
    let undocumented = |item: &str| {
        (
            at(None),
            Problem::Undocumented {
                item: item.to_string(),
            },
        )
    };
    assert_eq!(
        problems(&failures),
        [
            undocumented("double"),
            undocumented("origin"),
            undocumented("units.half"),
        ],
        "a Function, an Opaque, and a Function in a namespace each need an entry"
    );
}

#[test]
fn a_type_does_not_document_a_function_or_opaque_of_its_name() {
    // A type documents a kind of value, not the Function or Opaque sharing its name, which still needs an entry.
    let docs = MarkdownSource::new(
        "geometry",
        ORIGIN,
        r"# Geometry

Shapes and their measures.

## `double` {.type}

What doubling gives.

## `origin` {.type}

A point.

## `units.half`

Half a number.

```frost signature
geometry.units.half(n)
```

## `pen` {.type}

A pen.

### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```
",
    );
    let failures = failures(check_extension(&[docs], [geometry::extension(false)]));
    let undocumented = |item: &str| {
        (
            at(None),
            Problem::Undocumented {
                item: item.to_string(),
            },
        )
    };
    assert_eq!(
        problems(&failures),
        [undocumented("double"), undocumented("origin")],
        "a Function and an Opaque each need an entry, even beside a type of their name"
    );
}

#[test]
fn an_entry_and_a_type_may_share_a_name() {
    // Beside the entries for the Function `double` and the Opaque `origin`.
    let more = r"## `double` {.type}

What doubling gives.

## `origin` {.type}

A point.
";
    let checked = check_extension(&geometry::docs(more), [geometry::extension(false)]);
    assert_eq!(
        checked,
        Ok(()),
        "the entries document the Function and the Opaque; the types document kinds of value"
    );
}

#[test]
fn an_undocumented_member_of_a_type_named_like_a_namespace_fails() {
    let docs = MarkdownSource::new(
        "geometry",
        ORIGIN,
        r"# Geometry

Shapes and their measures.

## `double`

Twice a number.

```frost signature
geometry.double(n)
```

## `units.half`

Half a number.

```frost signature
geometry.units.half(n)
```

## `origin`

The origin.

## `pen` {.type}

A pen, whose member `ink` is undocumented.
",
    );
    let failures = failures(check_extension(&[docs], [geometry::extension(false)]));
    assert_eq!(
        problems(&failures),
        [(
            at(None),
            Problem::Undocumented {
                item: "pen.ink".to_string()
            }
        )]
    );
}

#[test]
fn an_entry_naming_nothing_fails() {
    let more = r"## `triple`

Thrice a number.

## `units.third`

A third of a number.
";
    let failures = geometry::check(more);
    assert_eq!(
        problems(&failures),
        [
            (at(Some("triple")), Problem::NamesNothing),
            (at(Some("units.third")), Problem::NamesNothing),
        ],
        "an entry, even in a namespace, names something"
    );
}

#[test]
fn a_member_naming_nothing_in_a_type_named_like_a_namespace_fails() {
    let docs = MarkdownSource::new(
        "geometry",
        ORIGIN,
        r"# Geometry

Shapes and their measures.

## `double`

Twice a number.

```frost signature
geometry.double(n)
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

### `pen.erase`

Not in the module's `pen`.

```frost signature
pen.erase()
```
",
    );
    let failures = failures(check_extension(&[docs], [geometry::extension(false)]));
    assert_eq!(
        problems(&failures),
        [(at(Some("pen.erase")), Problem::NamesNothing)]
    );
}

#[test]
fn coverage_is_of_the_union_of_the_configurations() {
    let more = r"## `extra`

Present in one configuration.

```frost signature
geometry.extra()
```
";
    let configurations = [geometry::extension(false), geometry::extension(true)];
    let checked = check_extension(&geometry::docs(more), configurations);
    assert_eq!(
        checked,
        Ok(()),
        "an entry for an item of any configuration names something"
    );

    let configurations = [geometry::extension(false), geometry::extension(true)];
    let failures = failures(check_extension(&geometry::docs(""), configurations));
    assert_eq!(
        problems(&failures),
        [(
            at(None),
            Problem::Undocumented {
                item: "extra".to_string()
            }
        )],
        "an item of any configuration needs an entry"
    );
}

#[test]
fn a_configuration_without_the_module_fails() {
    let without = ImporterBuilder::new().build();
    let with = ImporterBuilder::new()
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .build();
    let failures = failures(check(&geometry::docs(""), "ext.geometry", &[with, without]));
    assert_eq!(
        problems(&failures),
        [(at(None), Problem::Unregistered { configuration: 2 })]
    );
}

#[test]
fn unreadable_documentation_fails() {
    let docs = MarkdownSource::new("geometry", ORIGIN, "No title.\n");
    let failures = failures(check_extension(&[docs], [geometry::extension(false)]));
    let [failure] = failures.as_slice() else {
        panic!("one failure, not {failures:?}");
    };
    assert!(
        matches!(failure.problem, Problem::Unreadable(_)),
        "unreadable documentation fails as such, not {failure}"
    );
    assert_eq!(failure.location, at(None));
}

// -- Examples --

/// The reasons of the single example failure among `failures`, checking it is at `item`, example `ordinal`.
fn example_reasons(
    failures: &[frostlang_doc::Failure],
    item: Option<&str>,
    ordinal: u32,
) -> Vec<String> {
    match problems(failures).as_slice() {
        [
            (
                location,
                Problem::FailedExample {
                    ordinal: found,
                    reasons,
                },
            ),
        ] if *location == at(item) && *found == ordinal => reasons.clone(),
        other => panic!("one failing example, {item:?} number {ordinal}, not {other:?}"),
    }
}

/// An entry for `extra` holding a single example of `code` and `expectation`.
fn extra_example(code: &str, expectation: &str) -> String {
    format!(
        r"## `extra`

Present in one configuration.

```frost signature
geometry.extra()
```

```frost
{code}
#= {expectation}
```
"
    )
}

/// The reason the single example of `code` and `expectation`, in the entry `extra`, fails.
fn failing_reason(code: &str, expectation: &str) -> String {
    let more = extra_example(code, expectation);
    let checked = check_extension(&geometry::docs(&more), [geometry::extension(true)]);
    let reasons = example_reasons(&failures(checked), Some("extra"), 1);
    let [reason] = reasons.as_slice() else {
        panic!("one reason, for one configuration, not {reasons:?}");
    };
    reason.clone()
}

#[test]
fn a_passing_example_may_print_raise_and_import() {
    let more = r"## `extra`

Present in one configuration.

```frost signature
geometry.extra()
```

```frost
print('one')
print(geometry.extra())
error('out of range')
#= {printed: ['one', '1'], raises: ['OUT OF', 'range']}
```

```frost
is_map(import('std.math'))
#= {result: true}
```
";
    let checked = check_extension(&geometry::docs(more), [geometry::extension(true)]);
    assert_eq!(
        checked,
        Ok(()),
        "the module is bound, the standard library importable, and fragments match ignoring case"
    );
}

#[test]
fn an_example_with_the_wrong_result_fails() {
    let reason = failing_reason("geometry.extra()", "{result: 2}");
    assert_eq!(reason, "expected the result 2, but got 1");
}

#[test]
fn an_example_raising_where_a_result_is_expected_fails() {
    let reason = failing_reason("error('no')", "{result: 2}");
    assert!(
        reason.starts_with("expected the result 2, but it raised: ") && reason.contains("no"),
        "the reason gives the error: {reason}"
    );
}

#[test]
fn an_example_completing_where_an_error_is_expected_fails() {
    let reason = failing_reason("geometry.extra()", "{raises: 'no'}");
    assert_eq!(
        reason,
        r#"expected an error mentioning [ "no" ], but it completed with 1"#
    );
}

#[test]
fn an_example_raising_an_error_without_a_fragment_fails() {
    let reason = failing_reason("error('one two')", "{raises: ['one', 'three']}");
    assert!(
        reason.starts_with(r#"the error does not mention [ "three" ]; it reads: "#)
            && reason.contains("one two"),
        "the reason names only the missing fragment, and gives the error: {reason}"
    );
}

#[test]
fn an_example_printing_otherwise_fails() {
    let reason = failing_reason("print('a')", "{result: null, printed: ['b']}");
    assert_eq!(
        reason,
        r#"expected it to print [ "b" ], but it printed [ "a" ]"#
    );
}

#[test]
fn an_example_that_does_not_compile_fails() {
    let reason = failing_reason("unbound_name", "{result: 1}");
    assert!(
        reason.starts_with("it does not compile: ") && reason.contains("unbound_name"),
        "the reason gives the diagnostic: {reason}"
    );
}

#[test]
fn an_example_that_never_ends_fails() {
    let reason = failing_reason(
        r"defn forever(n) -> forever(n + 1)
forever(0)",
        "{result: 1}",
    );
    assert!(
        reason.starts_with("expected the result 1, but it raised: "),
        "the run is stopped, and fails: {reason}"
    );
}

#[test]
fn an_example_passes_if_any_configuration_passes() {
    let more = extra_example("geometry.extra()", "{result: 1}");
    let configurations = [geometry::extension(false), geometry::extension(true)];
    let checked = check_extension(&geometry::docs(&more), configurations);
    assert_eq!(checked, Ok(()));
}

#[test]
fn an_example_failing_in_every_configuration_gives_each_reason() {
    let more = extra_example("geometry.extra()", "{result: 2}");
    let configurations = [geometry::extension(true), geometry::extension(true)];
    let checked = check_extension(&geometry::docs(&more), configurations);
    let reasons = example_reasons(&failures(checked), Some("extra"), 1);
    assert_eq!(
        reasons,
        [
            "in configuration 1, expected the result 2, but got 1",
            "in configuration 2, expected the result 2, but got 1",
        ]
    );
}

#[test]
fn examples_are_numbered_within_their_item_or_their_document() {
    let docs = MarkdownSource::new(
        "geometry",
        ORIGIN,
        r"# Geometry

Shapes and their measures.

```frost
1
#= {result: 1}
```

```frost
1
#= {result: 0}
```

## `double`

Twice a number.

```frost signature
geometry.double(n)
```

```frost
1
#= {result: 1}
```

### Failing

```frost
1
#= {result: 0}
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
",
    );
    let failures = failures(check_extension(&[docs], [geometry::extension(false)]));
    let ordinals: Vec<_> = problems(&failures)
        .into_iter()
        .map(|(location, problem)| match problem {
            Problem::FailedExample { ordinal, .. } => (location, ordinal),
            other => panic!("only examples fail, not {other:?}"),
        })
        .collect();
    assert_eq!(
        ordinals,
        [(at(None), 2), (at(Some("double")), 2)],
        "the second example of the document, and the second of `double`, even under a section"
    );
}

#[test]
fn an_illustrative_example_must_parse_but_is_not_run() {
    let more = r"## `extra`

Present in one configuration.

```frost signature
geometry.extra()
```

```frost illustrative
unbound_shape.area()
```

```frost illustrative
def = 1
```
";
    let checked = check_extension(&geometry::docs(more), [geometry::extension(true)]);
    let problems = problems(&failures(checked));
    let [(location, Problem::Unparsable { ordinal, message })] = problems.as_slice() else {
        panic!("only the unparsable example fails, not {problems:?}");
    };
    assert_eq!(
        (location, *ordinal),
        (&at(Some("extra")), 2),
        "an illustrative example with unbound names passes; one with a syntax error fails"
    );
    assert!(!message.is_empty(), "the parser's message is given");
}

// -- Links --

#[test]
fn links_resolve_relatively_then_absolutely() {
    let more = r"## Links

To [`double`], [`pen.ink`], [`pen`], [`ext.geometry`], [`ext.geometry.units.half`], [`intro.welcome`], and [`lang.overview`].
";
    let checked = check_extension(&geometry::docs(more), [geometry::extension(false)]);
    assert_eq!(checked, Ok(()));
}

#[test]
fn a_broken_link_fails_where_it_is() {
    let more = r"## `extra`

See [`ext.geometry.missing`], [`nowhere`], and [`lang.missing`].
";
    let failures = geometry::check(more);
    let broken = |path: &str| {
        (
            at(Some("extra")),
            Problem::BrokenLink {
                path: path.to_string(),
                disambiguator: None,
            },
        )
    };
    // `extra` itself names nothing in this configuration.
    assert_eq!(
        problems(&failures),
        [
            (at(Some("extra")), Problem::NamesNothing),
            broken("ext.geometry.missing"),
            broken("nowhere"),
            broken("lang.missing"),
        ]
    );
}

#[frost_fn]
fn north() -> i64 {
    0
}

/// The documentation of `ext.compass`, documenting its function `north`.
const COMPASS: &str = r"# Compass

Directions.

## `north`

Up.
";

/// A configuration with the extension and another, `ext.compass`, documented by `compass_docs`.
fn with_compass(compass_docs: &'static str) -> Arc<Importer> {
    let compass = frostlang::Extension::builder("compass")
        .function(north_frost())
        .build()
        .with_docs([MarkdownSource::new(
            "compass",
            "the compass docs",
            compass_docs,
        )]);
    ImporterBuilder::new()
        .with_stdlib(Stdlib::complete(StdlibConfig::default()))
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .with_extension(compass)
        .expect("the extension's name is free")
        .build()
}

#[test]
fn links_into_modules_the_check_lacks_are_left_for_the_whole() {
    // An extension and a standard library module, neither in the configuration:
    // a check of the whole documentation resolves these.
    let more = r"## Links

To [`ext.absent.thing`] and [`std.fs.thing`].
";
    let without_fs = ImporterBuilder::new()
        .with_stdlib(Stdlib::contained(StdlibConfig::default()))
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .build();
    let checked = check(&geometry::docs(more), "ext.geometry", &[without_fs]);
    assert_eq!(checked, Ok(()));
}

#[test]
fn a_link_to_a_standard_library_module_that_does_not_exist_fails() {
    // Unlike an extension's, every standard library module's name is known, so a misspelled one is broken anywhere.
    let more = r"## Links

To [`std.maht.floor`].
";
    let failures = geometry::check(more);
    assert_eq!(
        problems(&failures),
        [(
            at(None),
            Problem::BrokenLink {
                path: "std.maht.floor".to_string(),
                disambiguator: None,
            }
        )]
    );
}

#[test]
fn links_into_another_module_in_the_configuration_must_resolve() {
    let more = r"## Links

To [`ext.compass.north`] and [`ext.compass.south`].
";
    let failures = failures(check(
        &geometry::docs(more),
        "ext.geometry",
        &[with_compass(COMPASS)],
    ));
    assert_eq!(
        problems(&failures),
        [(
            at(None),
            Problem::BrokenLink {
                path: "ext.compass.south".to_string(),
                disambiguator: None,
            }
        )]
    );
}

#[frost_fn]
fn overview() -> i64 {
    0
}

/// A configuration with the extension, documented, and a host component named `name`, holding the function `overview`, documented.
fn with_component(name: &'static str) -> Arc<Importer> {
    let docs = MarkdownSource::new(
        name,
        "the component docs",
        r"# Component

A host component.

## `overview`

A function.
",
    );
    let component = HostComponent::builder(name)
        .function(overview_frost())
        .build()
        .with_docs([docs]);
    ImporterBuilder::new()
        .with_stdlib(Stdlib::complete(StdlibConfig::default()))
        .with_extension(geometry::extension(false).with_docs(geometry::docs("")))
        .expect("an empty importer accepts any extension")
        .with_component(component)
        .expect("the component's name is free")
        .build()
}

#[test]
fn a_link_with_several_absolute_targets_fails() {
    let more = r"## Links

To [`lang.overview`].
";
    let failures = failures(check(
        &geometry::docs(more),
        "ext.geometry",
        &[with_component("lang")],
    ));
    let page = Target::Document {
        document: page(PageFamily::Language, "overview"),
    };
    let component_function = Target::Entry {
        document: DocumentId::Module {
            path: "lang".to_string(),
        },
        path: "overview".to_string(),
    };
    assert_eq!(
        problems(&failures),
        [(
            at(None),
            Problem::AmbiguousLink {
                path: "lang.overview".to_string(),
                disambiguator: None,
                // Both are items, and neither a global: no disambiguator tells them apart.
                candidates: vec![
                    Candidate {
                        target: component_function,
                        disambiguators: Vec::new(),
                    },
                    Candidate {
                        target: page,
                        disambiguators: Vec::new(),
                    },
                ],
            }
        )]
    );
}

#[test]
fn a_relative_link_shadows_an_absolute_one() {
    // The component `double` is linked to absolutely as `double`, which the module's own entry shadows.
    let configuration = with_component("double");
    let set = DocSet::from_importer(&configuration).expect("the set assembles");
    let from = DocumentId::Module {
        path: "ext.geometry".to_string(),
    };
    let own_entry = Target::Entry {
        document: from.clone(),
        path: "double".to_string(),
    };
    assert_eq!(
        set.resolve(&from, "double"),
        Resolution::Found(own_entry),
        "the module's own entry wins over the component"
    );
    let more = r"## Links

To [`double`].
";
    let checked = check(&geometry::docs(more), "ext.geometry", &[configuration]);
    assert_eq!(checked, Ok(()), "the shadowed link is no ambiguity");
}

#[test]
fn links_are_found_wherever_text_is() {
    let more = r"## Links in [`a_title`]

- [`a_list_item`]

| Column |
| --- |
| [`a_table_cell`] |

*[`emphasis`]* and **[`strong`]**.
";
    let failures = geometry::check(more);
    let paths: Vec<String> = problems(&failures)
        .into_iter()
        .map(|(location, problem)| match problem {
            Problem::BrokenLink {
                path,
                disambiguator: None,
            } if location == at(None) => path,
            other => panic!("only broken links fail, at no item, not {other:?} at {location}"),
        })
        .collect();
    assert_eq!(
        paths,
        [
            "a_title",
            "a_list_item",
            "a_table_cell",
            "emphasis",
            "strong"
        ]
    );
}

#[test]
fn entries_and_examples_are_found_under_sections_and_in_lists() {
    let docs = MarkdownSource::new(
        "geometry",
        ORIGIN,
        r"# Geometry

Shapes and their measures.

## Arithmetic

### `double`

Twice a number.

```frost signature
geometry.double(n)
```

- For instance:

  ```frost
  geometry.double(1)
  #= {result: 3}
  ```

### `units.half`

Half a number.

```frost signature
geometry.units.half(n)
```

## Values

### `origin`

The origin.

### `pen` {.type}

A pen.

#### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```
",
    );
    let failures = failures(check_extension(&[docs], [geometry::extension(false)]));
    let problems = problems(&failures);
    let [(location, Problem::FailedExample { ordinal: 1, .. })] = problems.as_slice() else {
        panic!("only the example in the list fails, so every entry is found: {problems:?}");
    };
    assert_eq!(*location, at(Some("double")));
}

#[test]
fn the_documentation_checked_replaces_that_the_configuration_carries() {
    // The configuration's copy names nothing in `triple`; the copy given to the check is complete.
    let registered = geometry::docs(TRIPLE);
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(registered))
        .expect("an empty importer accepts any extension")
        .build();
    let checked = check(&geometry::docs(""), "ext.geometry", &[importer]);
    assert_eq!(checked, Ok(()));
}

#[test]
fn unreadable_documentation_of_another_module_in_the_configuration_fails() {
    let failures = failures(check(
        &geometry::docs(""),
        "ext.geometry",
        &[with_compass("No title.\n")],
    ));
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
            path: "ext.compass".to_string()
        },
        "the failure is the other module's"
    );
}

// -- Reporting --

#[test]
fn each_failure_reads_as_its_origin_location_and_problem() {
    let origin = || MarkdownOrigin::Label("the docs".into());
    let failure = |item: Option<&str>, problem| Failure {
        origin: origin(),
        location: at(item),
        problem,
    };
    let cases = [
        (
            failure(None, Problem::Unregistered { configuration: 2 }),
            "the docs: `ext.geometry`: configuration 2 registers no module at this path",
        ),
        (
            failure(
                None,
                Problem::Undocumented {
                    item: "double".to_string(),
                },
            ),
            "the docs: `ext.geometry`: `double` has no entry",
        ),
        (
            failure(Some("triple"), Problem::NamesNothing),
            "the docs: `ext.geometry`, at `triple`: the entry names nothing in the module",
        ),
        (
            failure(None, Problem::UnknownNamespace),
            "the docs: `ext.geometry`: the module has no such namespace",
        ),
        (
            failure(
                None,
                Problem::MisnamedDocument {
                    module: "geometry".to_string(),
                },
            ),
            "the docs: `ext.geometry`: the document is not named for a namespace of `geometry`, as `geometry.<namespace>`",
        ),
        (
            failure(None, Problem::DuplicateDocument),
            "the docs: `ext.geometry`: another of the module's documents documents this namespace",
        ),
        (
            failure(None, Problem::OwnDocumentNotFirst),
            "the docs: `ext.geometry`: a module's own document, named for the module, comes first among its documents",
        ),
        (
            failure(
                Some("units.half"),
                Problem::MisplacedEntry {
                    belongs_in: Some("units".to_string()),
                },
            ),
            "the docs: `ext.geometry`, at `units.half`: the entry belongs in the document of `units`",
        ),
        (
            failure(Some("origin"), Problem::MisplacedEntry { belongs_in: None }),
            "the docs: `ext.geometry`, at `origin`: the entry belongs in the module's own document",
        ),
        (
            failure(Some("shape"), Problem::DocumentedTwice),
            "the docs: `ext.geometry`, at `shape`: it is documented in another of the module's documents too",
        ),
        (
            failure(
                Some("double"),
                Problem::FailedExample {
                    ordinal: 2,
                    reasons: vec!["first".to_string(), "second".to_string()],
                },
            ),
            "the docs: `ext.geometry`, at `double`: example 2: first; second",
        ),
        (
            failure(
                None,
                Problem::Unparsable {
                    ordinal: 1,
                    message: "expected a pattern".to_string(),
                },
            ),
            "the docs: `ext.geometry`: example 1 is not valid Frost: expected a pattern",
        ),
        (
            failure(
                None,
                Problem::BrokenLink {
                    path: "nowhere".to_string(),
                    disambiguator: Some(Disambiguator::Type),
                },
            ),
            "the docs: `ext.geometry`: the link to `type@nowhere` resolves to nothing",
        ),
        (
            failure(
                None,
                Problem::AmbiguousLink {
                    path: "x".to_string(),
                    disambiguator: None,
                    candidates: vec![
                        Candidate {
                            target: Target::Entry {
                                document: DocumentId::Globals,
                                path: "x".to_string(),
                            },
                            disambiguators: vec![Disambiguator::Item, Disambiguator::Global],
                        },
                        Candidate {
                            target: Target::Type {
                                document: DocumentId::Module {
                                    path: "ext.geometry".to_string(),
                                },
                                name: "x".to_string(),
                            },
                            disambiguators: vec![Disambiguator::Type],
                        },
                        Candidate {
                            target: Target::Document {
                                document: page(PageFamily::Language, "x"),
                            },
                            disambiguators: Vec::new(),
                        },
                    ],
                },
            ),
            "the docs: `ext.geometry`: the link to `x` may point to any of \
             `x` in the globals (as `item@x` or `global@x`); \
             `ext.geometry.x` (as `type@x`); \
             `lang.x` (no disambiguated link reaches it)",
        ),
        (
            failure(
                None,
                Problem::Unreadable(IngestError::Invalid {
                    origin: origin(),
                    line: 3,
                    column: 1,
                    message: "bad".to_string(),
                }),
            ),
            "the docs, line 3, column 1: bad",
        ),
    ];
    for (failure, expected) in cases {
        assert_eq!(failure.to_string(), expected, "{failure:?}");
    }
}

#[test]
fn a_failure_in_a_namespace_document_reads_as_the_namespace_s_path() {
    let units = DocumentId::Namespace {
        module: "ext.geometry".to_string(),
        namespace: "units".to_string(),
    };
    let failure = Failure {
        origin: MarkdownOrigin::Label("the units docs".into()),
        location: Location {
            document: units.clone(),
            item: Some("origin".to_string()),
        },
        problem: Problem::AmbiguousLink {
            path: "half".to_string(),
            disambiguator: Some(Disambiguator::Item),
            candidates: vec![
                Candidate {
                    target: Target::Entry {
                        document: units.clone(),
                        path: "units.half".to_string(),
                    },
                    disambiguators: Vec::new(),
                },
                Candidate {
                    target: Target::Document { document: units },
                    disambiguators: Vec::new(),
                },
            ],
        },
    };
    assert_eq!(
        failure.to_string(),
        "the units docs: `ext.geometry.units`, at `origin`: the link to `item@half` may point to any of \
         `ext.geometry.units.half` (no disambiguated link reaches it); \
         `ext.geometry.units` (no disambiguated link reaches it)"
    );
}

/// An entry for `triple`, which names nothing in the extension.
const TRIPLE: &str = r"## `triple`

Thrice.
";

#[test]
fn a_doc_error_reads_as_a_count_and_each_failure() {
    let more = r"## `triple`

Thrice.

## `quadruple`

Four times.
";
    let error = check_extension(&geometry::docs(more), [geometry::extension(false)])
        .expect_err("the entries name nothing");
    assert_eq!(
        error.to_string(),
        r"the documentation fails 2 checks:
the geometry docs: `ext.geometry`, at `triple`: the entry names nothing in the module
the geometry docs: `ext.geometry`, at `quadruple`: the entry names nothing in the module"
    );
    let error = check_extension(&geometry::docs(TRIPLE), [geometry::extension(false)])
        .expect_err("the entry names nothing");
    assert!(
        error
            .to_string()
            .starts_with("the documentation fails 1 check:\n"),
        "one failure is a check, not checks: {error}"
    );
}

#[test]
fn a_constant_value_is_never_required() {
    // A module of nothing but data needs no entries.
    let component = HostComponent::builder("data")
        .value("answer", Value::Int(42))
        .build();
    let importer = ImporterBuilder::new()
        .with_component(component)
        .expect("the name is free")
        .build();
    let docs = MarkdownSource::new(
        "data",
        ORIGIN,
        r"# Data

Only data.
",
    );
    assert_eq!(check(&[docs], "data", &[importer]), Ok(()));
}
