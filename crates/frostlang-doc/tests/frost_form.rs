//! The Frost form of the documentation: the IR serialized through the serde bridge, as a script sees it.

use frostlang::compile::{CompilerOptions, compile_in_scope};
use frostlang::{Value, Vm, to_value};
use frostlang_doc::{Expectation, Outcome};

use crate::geometry;
use crate::helpers::{read_module, read_page, strings};

/// The tail of `source`, run with `doc` bound to `value`.
pub(crate) fn run_with_doc(source: &str, value: Value) -> Value {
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

```frost signature
rng.int()
```

```frost
1
#= {result: 1}
```

```frost illustrative
x
```

See [`rng`] and *more*.

| A |
| :-- |
| a |
";
    let module = read_module("fixture", markdown);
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
                        item_kind: 'function',
                        summary: [{kind: 'text', text: 'An Int, as '}, {kind: 'code', code: 'x'}, {kind: 'text', text: '.'}],
                        body: [
                            {kind: 'signature', path: 'rng.int', forms: [{parameters: [], rest: null}]},
                            {kind: 'example', code: '1', expect: {result: 1}},
                            {kind: 'example', code: 'x', expect: null},
                            {
                                kind: 'paragraph',
                                text: [
                                    {kind: 'text', text: 'See '},
                                    {
                                        kind: 'link',
                                        target: {
                                            kind: 'frost',
                                            path: 'rng',
                                            disambiguator: null,
                                            target: {kind: 'type', document: {kind: 'module', path: 'ext.fixture'}, name: 'rng'},
                                        },
                                        text: [{kind: 'code', code: 'rng'}],
                                    },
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

## `u64` {.type}

A type.

## `u64`

A constant.
";
    let module = read_module("fixture", markdown);
    let value = to_value(&module).expect("the module serializes");
    let source = r"
        def fixture = {kind: 'module', path: 'ext.fixture'}
        def frost = fn path, disambiguator, target -> {kind: 'frost', path, disambiguator, target}
        def u64_type = {kind: 'type', document: fixture, name: 'u64'}
        def u64_entry = {kind: 'entry', document: fixture, path: 'u64'}
        def map_entry = {kind: 'entry', document: {kind: 'globals'}, path: 'map'}
        match doc.summary {
            [
                {kind: 'link', target: (frost('u64', 'type', u64_type))},
                {kind: 'text', text: ' '},
                {kind: 'link', target: (frost('u64', 'item', u64_entry))},
                {kind: 'text', text: ' '},
                {kind: 'link', target: (frost('map', 'global', map_entry))},
            ] => 'matched',
            _ => doc.summary,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "a disambiguated link holds its bare path, its disambiguator, and its target, but the summary was {}",
        result.to_pretty_string()
    );
}

#[test]
fn a_link_to_a_section_is_a_kind_of_its_own() {
    let markdown = r"# Title

[rest](frost:ext.fixture#rest-parameters) [module](frost:ext.fixture) [lacked](frost:std.math#rounding)

## Rest parameters
";
    let module = read_module("fixture", markdown);
    let value = to_value(&module).expect("the module serializes");
    // Compared whole, so that no key is more or fewer: a link to a section has no disambiguator.
    let source = r"
        def fixture = {kind: 'module', path: 'ext.fixture'}
        def section = {
            kind: 'frost_section',
            path: 'ext.fixture',
            section: 'rest-parameters',
            target: {kind: 'section', document: fixture, name: 'rest-parameters'},
        }
        def module = {
            kind: 'frost',
            path: 'ext.fixture',
            disambiguator: null,
            target: {kind: 'document', document: fixture},
        }
        def lacked = {kind: 'frost_section', path: 'std.math', section: 'rounding', target: null}
        match doc.summary {
            [
                {kind: 'link', target: (section)},
                {kind: 'text', text: ' '},
                {kind: 'link', target: (module)},
                {kind: 'text', text: ' '},
                {kind: 'link', target: (lacked)},
            ] => 'matched',
            _ => doc.summary,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "a link to a section is a `frost_section` holding its path, section, and target, beside a `frost` link, but the summary was {}",
        result.to_pretty_string()
    );
}

#[test]
fn a_section_holds_its_name() {
    let markdown = r"# Title

Summary.

## Rest parameters

## ?!
";
    let page = read_page("fixture", markdown);
    let value = to_value(&page).expect("the page serializes");
    // Compared whole, so that no key is more or fewer: a section whose heading makes no name has Null.
    let source = r"
        def expected = [
            {kind: 'section', title: [{kind: 'text', text: 'Rest parameters'}], name: 'rest-parameters', content: []},
            {kind: 'section', title: [{kind: 'text', text: '?!'}], name: null, content: []},
        ]
        if doc.body == expected: 'matched' else: doc.body
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "each section holds its name, or Null for none, but the body was {}",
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
    let module = read_module("fixture", markdown);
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
fn a_signature_takes_its_frost_form() {
    let markdown = r"# Title

Summary.

## `dig`

Reads a path.

```frost signature
dig(collection)
dig(collection, ...keys)
```
";
    let module = read_module("fixture", markdown);
    let value = to_value(&module).expect("the module serializes");
    // Compared whole, so that no key is more or fewer: an absent rest is Null.
    let source = r"
        match doc.body {
            [{kind: 'entry', body: [signature]}] => signature == {
                kind: 'signature',
                path: 'dig',
                forms: [
                    {parameters: ['collection'], rest: null},
                    {parameters: ['collection'], rest: 'keys'},
                ],
            },
            _ => doc.body,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::Bool(true),
        "the signature's Frost form, in its entry's body, was {}",
        result.to_pretty_string()
    );
}

#[test]
fn an_entry_holds_the_kind_of_item_it_documents() {
    let markdown = r"# Title

Summary.

## `double`

Doubles a number.

```frost signature
fixture.double(n)
```

## `units` {.namespace}

Units of measure.

## `full_turn`

The degrees in a full turn.
";
    let module = read_module("fixture", markdown);
    let value = to_value(&module).expect("the module serializes");
    // The keys compared whole, so that `item_kind` is beside the entry's other keys, not in place of one.
    let source = r"
        def kinds = doc.body @ map(fn entry -> [entry.path, entry.item_kind])
        def keys_of_each = doc.body @ map(keys)
        [kinds, keys_of_each]
    ";
    let result = run_with_doc(source, value);
    let expected = run_with_doc(
        r"
            def entry_keys = ['body', 'item_kind', 'kind', 'path', 'summary']
            [
                [['double', 'function'], ['units', 'namespace'], ['full_turn', 'constant']],
                [entry_keys, entry_keys, entry_keys],
            ]
        ",
        Value::Null,
    );
    assert_eq!(
        result,
        expected,
        "each entry's `item_kind` is its kind's name in snake case, but the kinds and keys were {}",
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

#[test]
fn a_doc_set_takes_its_frost_form() {
    let more = r"## Links

To [`std.math`] and [`double`].
";
    let value = to_value(&geometry::set(more)).expect("the set serializes");
    // The extension's document, the index's records and the references about it, and the globals' document first of all.
    // `double` is linked to under no entry, so from the document itself; `units.half` from the entry `double`.
    let source = r"
        def geometry = {kind: 'module', path: 'ext.geometry'}
        def double = {kind: 'entry', document: geometry, path: 'double'}
        def half = {kind: 'entry', document: geometry, path: 'units.half'}
        def about_geometry = fn record -> record.target.document == geometry
        def parts = [
            doc.documents,
            filter(doc.documents, fn document -> document.document == geometry),
            filter(doc.index, about_geometry),
            filter(doc.references, about_geometry),
        ]
        match parts {
            [
                [{document: {kind: 'globals'}, content: {name: 'globals'}}, ..._],
                [{
                    content: {
                        name: 'geometry',
                        body: [
                            {
                                kind: 'entry',
                                path: 'double',
                                item_kind: 'function',
                                summary: [
                                    {kind: 'text'},
                                    {kind: 'link', target: {kind: 'frost', path: 'units.half', disambiguator: null, target: (half)}},
                                    {kind: 'text'},
                                ],
                            },
                            _,
                            _,
                            _,
                            {
                                kind: 'section',
                                content: [{
                                    kind: 'paragraph',
                                    text: [
                                        _,
                                        {kind: 'link', target: {kind: 'frost', path: 'std.math', target: null}},
                                        _,
                                        {kind: 'link', target: {kind: 'frost', path: 'double', target: (double)}},
                                        _,
                                    ],
                                }],
                            },
                        ],
                    },
                }],
                [
                    {target: {kind: 'document', document: (geometry)}, item_kind: null},
                    {target: {kind: 'entry', path: 'double'}, item_kind: 'function'},
                    {target: (half), item_kind: 'function'},
                    {target: {kind: 'entry', path: 'origin'}, item_kind: 'constant'},
                    {target: {kind: 'type', name: 'pen'}, item_kind: null},
                    ..._
                ],
                [
                    {target: (double), referenced_by: [{kind: 'document', document: (geometry)}]},
                    {target: (half), referenced_by: [(double)]},
                ],
            ] => 'matched',
            _ => parts @ map(fn part -> if is_array(part): take(part, 6) else: part),
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "the set's Frost form is Maps of documents with their identities, the index, and the references, but was {}",
        result.to_pretty_string()
    );
}

#[test]
fn every_index_record_is_a_target_and_an_item_kind() {
    let value = to_value(&geometry::set("")).expect("the set serializes");
    // Records of every kind of target, whatever the enum behind them, share one shape.
    let source = r"
        def shapes = doc.index @ map(fn record -> [record.target.kind, keys(record)])
        def target_kinds = shapes @ map(fn shape -> shape[0]) @ unique() @ sorted()
        def odd = shapes @ filter(fn shape -> shape[1] != ['item_kind', 'target'])
        [target_kinds, odd]
    ";
    let result = run_with_doc(source, value);
    let expected = run_with_doc(r"[['document', 'entry', 'type'], []]", Value::Null);
    assert_eq!(
        result,
        expected,
        "a record of a document, an entry, or a type is a Map of exactly `target` and `item_kind`, but was {}",
        result.to_pretty_string()
    );
}

#[test]
fn a_link_to_a_section_takes_its_frost_form_in_a_doc_set() {
    let more = r"## Links

To [these links](frost:ext.geometry#links).
";
    let value = to_value(&geometry::set(more)).expect("the set serializes");
    // The section of links follows the extension's two entries, its type, and the entry `origin`.
    let source = r"
        def geometry = {kind: 'module', path: 'ext.geometry'}
        def links = {kind: 'section', document: geometry, name: 'links'}
        def link = {kind: 'frost_section', path: 'ext.geometry', section: 'links', target: links}
        def parts = [
            filter(doc.documents, fn document -> document.document == geometry),
            filter(doc.references, fn reference -> reference.target == links),
        ]
        match parts {
            [
                [{content: {body: [_, _, _, _, {kind: 'section', name: 'links', content: [{text: [_, {target: (link)}, _]}]}]}}],
                [{target: (links), referenced_by: [{kind: 'document', document: (geometry)}]}],
            ] => 'matched',
            _ => parts,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "a link to a section holds its path and section as written, and its target is a section by its document and name, but was {}",
        result.to_pretty_string()
    );
}
