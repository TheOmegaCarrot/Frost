//! The Frost form of the documentation: the IR serialized through the serde bridge, as a script sees it.

use frostlang::compile::{CompilerOptions, compile_in_scope};
use frostlang::{Docs, Value, Vm, to_value};
use frostlang_doc::{Expectation, Module, Outcome};

use crate::helpers::strings;

/// The tail of `source`, run with `doc` bound to `value`.
fn run_with_doc(source: &str, value: Value) -> Value {
    let output = compile_in_scope("test", source, CompilerOptions::new(), &["doc"])
        .unwrap_or_else(|errors| panic!("the script compiles:\n{}", errors.render_narrated()));
    let closure = output
        .code
        .close([("doc", value)])
        .expect("`doc` is supplied");
    let result = Vm::factory()
        .build(closure)
        .run()
        .unwrap_or_else(|error| panic!("the script runs: {}", error.into_error().message()));
    result.tail().clone()
}

#[test]
fn a_script_matches_on_the_documentation_by_kind() {
    let markdown = r"# Title

Summary.

## `rng` {.type}

A generator.

### `rng.int`

An Int, as `x`.

```frost
1
#= {result: 1}
```

```frost illustrative
x
```

See [`seed`] and *more*.

| A |
| :-- |
| a |
";
    let module =
        Module::from_docs(&Docs::new("fixture", "a test", markdown)).expect("the module reads");
    let value = to_value(&module).expect("the module serializes");
    let source = r"
        match doc {
            {
                name: 'fixture',
                title: 'Title',
                summary: [{kind: 'text', text: 'Summary.'}],
                body: [{
                    kind: 'type',
                    name: 'rng',
                    summary: [{kind: 'text', text: 'A generator.'}],
                    body: [{
                        kind: 'entry',
                        path: 'rng.int',
                        summary: [{kind: 'text', text: 'An Int, as '}, {kind: 'code', code: 'x'}, {kind: 'text', text: '.'}],
                        body: [
                            {kind: 'example', code: '1', expect: {result: 1}},
                            {kind: 'example', code: 'x', expect: null},
                            {
                                kind: 'paragraph',
                                text: [
                                    {kind: 'text', text: 'See '},
                                    {kind: 'link', target: {kind: 'frost', path: 'seed', disambiguator: null}, text: [{kind: 'code', code: 'seed'}]},
                                    {kind: 'text', text: ' and '},
                                    {kind: 'emphasis', text: [{kind: 'text', text: 'more'}]},
                                    {kind: 'text', text: '.'},
                                ],
                            },
                            {
                                kind: 'table',
                                alignments: ['left'],
                                header: [[{kind: 'text', text: 'A'}]],
                                rows: [[[{kind: 'text', text: 'a'}]]],
                            },
                        ],
                    }],
                }],
            } => 'matched',
            _ => doc,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "the Frost form is Maps tagged by `kind`, but was {}",
        result.to_pretty_string()
    );
}

#[test]
fn a_disambiguated_link_names_its_disambiguator() {
    let markdown = r"# Title

[`type@u64`] [`item@u64`] [`global@map`]
";
    let module =
        Module::from_docs(&Docs::new("fixture", "a test", markdown)).expect("the module reads");
    let value = to_value(&module).expect("the module serializes");
    let source = r"
        def frost = fn path, disambiguator -> {kind: 'frost', path, disambiguator}
        match doc.summary {
            [
                {kind: 'link', target: (frost('u64', 'type'))},
                {kind: 'text', text: ' '},
                {kind: 'link', target: (frost('u64', 'item'))},
                {kind: 'text', text: ' '},
                {kind: 'link', target: (frost('map', 'global'))},
            ] => 'matched',
            _ => doc.summary,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "a disambiguated link's target holds its bare path and its disambiguator, but the summary was {}",
        result.to_pretty_string()
    );
}

#[test]
fn a_url_link_a_list_and_absent_values_take_their_frost_form() {
    let markdown = r"# Title

Summary.

1. [site](https://example.com)

```
plain
```
";
    let module =
        Module::from_docs(&Docs::new("fixture", "a test", markdown)).expect("the module reads");
    let value = to_value(&module).expect("the module serializes");
    let source = r"
        match doc.body {
            [{
                kind: 'list',
                ordered: true,
                items: [[{
                    kind: 'paragraph',
                    text: [{kind: 'link', target: {kind: 'url', url: 'https://example.com'}, text: [{kind: 'text', text: 'site'}]}],
                }]],
            }, {kind: 'code', language: null, code: 'plain'}] => 'matched',
            _ => doc.body,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "the list's Frost form was {}",
        result.to_pretty_string()
    );
}

#[test]
fn an_expectation_takes_the_form_of_its_written_map() {
    // Each expectation, and the Frost Map it must equal exactly: no key more, none fewer.
    // The Map has the keys and shape of a written expectation,
    // with `raises` always an Array, even where an author may write one fragment as a String.
    let cases = [
        (Outcome::Result(Value::Int(4)), None, "{result: 4}"),
        (Outcome::Result(Value::Null), None, "{result: null}"),
        (
            Outcome::Raises(strings(&["one"])),
            None,
            "{raises: ['one']}",
        ),
        (
            Outcome::Raises(strings(&["one", "two"])),
            Some(strings(&["a"])),
            "{raises: ['one', 'two'], printed: ['a']}",
        ),
        (
            Outcome::Result(Value::Int(1)),
            Some(Vec::new()),
            "{result: 1, printed: []}",
        ),
    ];
    for (outcome, printed, expected) in cases {
        let expectation = Expectation { outcome, printed };
        let value = to_value(&expectation).expect("the expectation serializes");
        let equal = run_with_doc(&format!("doc == {expected}"), value.clone());
        assert_eq!(
            equal,
            Value::Bool(true),
            "{expectation:?} takes the Frost form {expected}, not {}",
            value.to_debug_string()
        );
    }
}
