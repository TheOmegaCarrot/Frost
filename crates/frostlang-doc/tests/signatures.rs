//! Signatures: the `frost signature` fence that begins a function's entry, as read, checked against the module, and rendered;
//! and the kind of item each entry documents, which its signature or its `{.namespace}` mark says, checked against the module.
//!
//! Malformed and misplaced signatures and marks are rejected on reading; `rejections.rs` covers those.

use frostlang::compile::{CompilerOptions, compile_in_scope};
use frostlang::native::{Optional, Rest};
use frostlang::{
    Arity, Extension, ExtensionBuilder, FrostOpaque, ImporterBuilder, MarkdownSource, Value, Vm,
    frost_fn,
};
use frostlang_doc::{
    Block, CallForm, DocSet, Document, DocumentId, ItemKind, Location, Problem, check_extension,
    mdbook,
};

use crate::helpers::{paragraph, text};

// -- The fixture: `ext.calls`, holding Functions of each arity, built anew for each case --

/// `Exact(2)`.
#[frost_fn]
fn pair(a: i64, b: i64) -> i64 {
    a + b
}

/// `Between(1, 3)`.
#[frost_fn]
fn span(a: i64, b: Optional<i64>, c: Optional<i64>) -> i64 {
    a + b.0.unwrap_or(0) + c.0.unwrap_or(0)
}

/// `AtLeast(1)`.
#[frost_fn]
fn gather(first: i64, more: Rest<i64>) -> i64 {
    first + more.0.iter().sum::<i64>()
}

/// `AtLeast(0)`.
#[frost_fn]
fn gather_all(items: Rest<i64>) -> i64 {
    items.0.iter().sum()
}

/// `Exact(1)`, held in the namespace `tools`.
#[frost_fn]
fn spin(n: i64) -> i64 {
    n
}

/// The payload of an Opaque item.
#[derive(Debug)]
struct Token;

impl FrostOpaque for Token {
    fn type_name() -> &'static str {
        "Token"
    }

    fn try_to_string(&self) -> Option<String> {
        None
    }
}

/// The label of the documentation's origin.
const ORIGIN: &str = "the calls docs";

/// `ext.calls`, holding what `items` adds to an empty extension.
fn calls(items: impl FnOnce(ExtensionBuilder) -> ExtensionBuilder) -> Extension {
    items(Extension::builder("calls")).build()
}

/// The own document of `ext.calls`: a title and summary, then `body`.
fn own_docs(body: &str) -> MarkdownSource {
    MarkdownSource::new(
        "calls",
        ORIGIN,
        format!(
            r"# Calls

Functions of each arity.

{body}"
        ),
    )
}

/// An entry for `path` whose body is a signature of `lines`.
fn signed(path: &str, lines: &[&str]) -> String {
    let lines = lines.join("\n");
    format!(
        r"## `{path}`

What it does.

```frost signature
{lines}
```
"
    )
}

/// The item and problem of each failure of checking `docs` against `extension`, all in the module's own document; none if it passes.
fn problems_of(docs: Vec<MarkdownSource>, extension: Extension) -> Vec<(Option<String>, Problem)> {
    let Err(error) = check_extension(&docs, [extension]) else {
        return Vec::new();
    };
    error
        .failures()
        .iter()
        .map(|failure| {
            assert_eq!(
                failure.location.document,
                DocumentId::Module {
                    path: "ext.calls".to_string()
                },
                "the failure is in the module's own document: {failure}"
            );
            (failure.location.item.clone(), failure.problem.clone())
        })
        .collect()
}

/// The item and problem of each failure of checking an own document of `body` against `extension`.
fn problems(body: &str, extension: Extension) -> Vec<(Option<String>, Problem)> {
    problems_of(vec![own_docs(body)], extension)
}

/// The failure at the entry `item` for `problem`.
fn at(item: &str, problem: Problem) -> (Option<String>, Problem) {
    (Some(item.to_string()), problem)
}

fn with_pair(calls: ExtensionBuilder) -> ExtensionBuilder {
    calls.function(pair_frost())
}

fn with_span(calls: ExtensionBuilder) -> ExtensionBuilder {
    calls.function(span_frost())
}

fn with_gather(calls: ExtensionBuilder) -> ExtensionBuilder {
    calls.function(gather_frost())
}

fn with_gather_all(calls: ExtensionBuilder) -> ExtensionBuilder {
    calls.function(gather_all_frost())
}

fn with_tools(calls: ExtensionBuilder) -> ExtensionBuilder {
    calls.module("tools", |tools| tools.function(spin_frost()))
}

/// The problem of the line `line`, which does not fit `arity`.
fn misfit(line: &str, arity: Arity) -> Problem {
    Problem::SignatureLineMisfit {
        line: line.to_string(),
        arity,
    }
}

/// The problem of a missing line of `count` names, then a rest if `rest`, which `arity` calls for.
fn lacks(count: usize, rest: bool, arity: Arity) -> Problem {
    Problem::SignatureLacksLine { count, rest, arity }
}

// -- Reading --

#[test]
fn a_signature_reads_as_the_path_its_lines_call_and_their_forms() {
    let docs = own_docs(
        r"## `gather`

Sums.

```frost signature
calls.gather()
calls.gather(first)
calls.gather(first, ...more)
calls.gather(...all)
```

More about it.
",
    );
    let document = Document::read_module(&docs).expect("the document reads");
    let form = |parameters: &[&str], rest: Option<&str>| CallForm {
        parameters: parameters.iter().map(ToString::to_string).collect(),
        rest: rest.map(str::to_string),
    };
    let expected = Block::Entry {
        path: "gather".to_string(),
        item_kind: ItemKind::Function,
        summary: vec![text("Sums.")],
        body: vec![
            Block::Signature {
                path: "calls.gather".to_string(),
                forms: vec![
                    form(&[], None),
                    form(&["first"], None),
                    form(&["first"], Some("more")),
                    form(&[], Some("all")),
                ],
            },
            paragraph("More about it."),
        ],
    };
    assert_eq!(
        document.body,
        [expected],
        "each line is a form: an empty list, plain names, and a rest, with or without names before it"
    );
}

#[test]
fn a_type_s_member_has_a_signature() {
    let docs = own_docs(
        r"## `shape` {.type}

A shape.

### `shape.scale`

Scales it.

```frost signature
shape.scale(factor)
```
",
    );
    let document = Document::read_module(&docs).expect("the document reads");
    let [Block::Type { body, .. }] = document.body.as_slice() else {
        panic!("one type, not {:?}", document.body);
    };
    let [Block::Entry { body, .. }] = body.as_slice() else {
        panic!("one member, not {body:?}");
    };
    assert!(
        matches!(body.as_slice(), [Block::Signature { path, .. }] if path == "shape.scale"),
        "the member's body is its signature: {body:?}"
    );
}

#[test]
fn a_call_form_is_written_as_a_signature_line() {
    let cases = [
        (vec![], None, "f()"),
        (vec!["a"], None, "f(a)"),
        (vec!["a", "b"], None, "f(a, b)"),
        (vec![], Some("rest"), "f(...rest)"),
        (vec!["a", "b"], Some("rest"), "f(a, b, ...rest)"),
    ];
    for (parameters, rest, expected) in cases {
        let form = CallForm {
            parameters: parameters.into_iter().map(str::to_string).collect(),
            rest: rest.map(str::to_string),
        };
        assert_eq!(form.written("f"), expected, "{form:?}");
    }
}

#[test]
fn a_signature_survives_the_round_trip_as_a_signature_fence() {
    let markdown = r"# Calls

Functions of each arity.

## `gather`

Sums.

```frost signature
calls.gather(first)
calls.gather(first, ...more)
```

```frost
calls.gather(1, 2, 3)
#= {result: 6}
```
";
    let document = Document::read_module(&MarkdownSource::new("calls", ORIGIN, markdown))
        .expect("the document reads");
    assert_eq!(
        document.to_markdown(),
        markdown,
        "a signature is written back as the fence it was read from"
    );
}

// -- Checking: a Function with an exact arity --

#[test]
fn an_exact_signature_names_every_argument_on_each_line() {
    let body = signed("pair", &["calls.pair(a, b)"]);
    assert_eq!(problems(&body, calls(with_pair)), []);
}

#[test]
fn lines_may_share_a_count_differing_by_names() {
    let body = signed(
        "pair",
        &["calls.pair(map, key)", "calls.pair(array, index)"],
    );
    assert_eq!(
        problems(&body, calls(with_pair)),
        [],
        "two forms of one count, as for arguments of different kinds"
    );
}

#[test]
fn an_exact_signature_line_of_another_count_or_with_a_rest_fails() {
    let body = signed(
        "pair",
        &[
            "calls.pair(a)",
            "calls.pair(a, b)",
            "calls.pair(a, b, c)",
            "calls.pair(a, ...b)",
        ],
    );
    let exact = Arity::Exact(2);
    assert_eq!(
        problems(&body, calls(with_pair)),
        [
            at("pair", misfit("calls.pair(a)", exact)),
            at("pair", misfit("calls.pair(a, b, c)", exact)),
            at("pair", misfit("calls.pair(a, ...b)", exact)),
        ],
        "each line not naming exactly two, with no rest, fails"
    );
}

// -- Checking: a Function with a bounded range of arities --

#[test]
fn a_bounded_signature_runs_from_the_shortest_to_the_longest() {
    let body = signed(
        "span",
        &["calls.span(a)", "calls.span(a, b)", "calls.span(a, b, c)"],
    );
    assert_eq!(problems(&body, calls(with_span)), []);
}

#[test]
fn a_bounded_signature_may_skip_a_count_between_its_bounds() {
    // The Function itself rejects the count left out.
    let body = signed("span", &["calls.span(a)", "calls.span(a, b, c)"]);
    assert_eq!(problems(&body, calls(with_span)), []);
}

#[test]
fn a_bounded_signature_may_repeat_a_count() {
    let body = signed(
        "span",
        &[
            "calls.span(a)",
            "calls.span(x, y)",
            "calls.span(a, b, c)",
            "calls.span(x, y, z)",
        ],
    );
    assert_eq!(problems(&body, calls(with_span)), []);
}

#[test]
fn a_bounded_signature_lacking_its_shortest_or_longest_line_fails() {
    let between = Arity::Between(1, 3);
    assert_eq!(
        problems(
            &signed("span", &["calls.span(a)", "calls.span(a, b)"]),
            calls(with_span)
        ),
        [at("span", lacks(3, false, between))],
        "no line names the most arguments"
    );
    assert_eq!(
        problems(
            &signed("span", &["calls.span(a, b)", "calls.span(a, b, c)"]),
            calls(with_span)
        ),
        [at("span", lacks(1, false, between))],
        "no line names the fewest arguments"
    );
    assert_eq!(
        problems(&signed("span", &["calls.span(a, b)"]), calls(with_span)),
        [
            at("span", lacks(1, false, between)),
            at("span", lacks(3, false, between)),
        ],
        "a line between the bounds reaches neither"
    );
}

#[test]
fn a_bounded_signature_line_outside_its_bounds_or_with_a_rest_fails() {
    let between = Arity::Between(1, 3);
    assert_eq!(
        problems(
            &signed(
                "span",
                &[
                    "calls.span()",
                    "calls.span(a)",
                    "calls.span(a, b, c)",
                    "calls.span(a, b, c, d)",
                ]
            ),
            calls(with_span)
        ),
        [
            at("span", misfit("calls.span()", between)),
            at("span", misfit("calls.span(a, b, c, d)", between)),
        ],
        "a line naming too few or too many fails"
    );
    assert_eq!(
        problems(
            &signed("span", &["calls.span(a, ...rest)"]),
            calls(with_span)
        ),
        [
            at("span", misfit("calls.span(a, ...rest)", between)),
            at("span", lacks(1, false, between)),
            at("span", lacks(3, false, between)),
        ],
        "a rest is no line of a bounded count"
    );
}

// -- Checking: a Function with an open arity --

#[test]
fn an_open_signature_names_its_fixed_arguments_then_a_rest() {
    let body = signed("gather", &["calls.gather(first, ...more)"]);
    assert_eq!(problems(&body, calls(with_gather)), []);
}

#[test]
fn an_open_signature_may_add_lines_of_at_least_its_fixed_count() {
    let body = signed(
        "gather",
        &[
            "calls.gather(first)",
            "calls.gather(first, second)",
            "calls.gather(first, ...more)",
        ],
    );
    assert_eq!(problems(&body, calls(with_gather)), []);
}

#[test]
fn an_open_signature_without_a_rest_line_fails() {
    let body = signed(
        "gather",
        &["calls.gather(first)", "calls.gather(first, second)"],
    );
    assert_eq!(
        problems(&body, calls(with_gather)),
        [at("gather", lacks(1, true, Arity::AtLeast(1)))],
        "however many lines name fixed counts, the open count needs a rest"
    );
}

#[test]
fn an_open_signature_line_naming_too_few_or_another_count_before_its_rest_fails() {
    let at_least = Arity::AtLeast(1);
    assert_eq!(
        problems(
            &signed(
                "gather",
                &["calls.gather()", "calls.gather(first, ...more)"]
            ),
            calls(with_gather)
        ),
        [at("gather", misfit("calls.gather()", at_least))],
        "a line without a rest names at least the fixed count"
    );
    assert_eq!(
        problems(
            &signed("gather", &["calls.gather(first, second, ...more)"]),
            calls(with_gather)
        ),
        [
            at(
                "gather",
                misfit("calls.gather(first, second, ...more)", at_least)
            ),
            at("gather", lacks(1, true, at_least)),
        ],
        "a line with a rest names exactly the fixed count before it"
    );
    assert_eq!(
        problems(
            &signed("gather", &["calls.gather(...all)"]),
            calls(with_gather)
        ),
        [
            at("gather", misfit("calls.gather(...all)", at_least)),
            at("gather", lacks(1, true, at_least)),
        ],
        "a rest does not stand for a fixed argument"
    );
}

#[test]
fn a_signature_of_any_number_of_arguments_is_a_rest_alone() {
    assert_eq!(
        problems(
            &signed("gather_all", &["calls.gather_all(...items)"]),
            calls(with_gather_all)
        ),
        []
    );
    assert_eq!(
        problems(
            &signed("gather_all", &["calls.gather_all()", "calls.gather_all(a)"]),
            calls(with_gather_all)
        ),
        [at("gather_all", lacks(0, true, Arity::AtLeast(0)))]
    );
}

// -- Checking: an entry's kind, and what its signature calls --

#[test]
fn a_function_documented_without_a_signature_fails() {
    let body = r"## `pair`

Adds two numbers.
";
    assert_eq!(
        problems(body, calls(with_pair)),
        [at(
            "pair",
            Problem::KindMismatch {
                documented: ItemKind::Constant,
                actual: ItemKind::Function,
            }
        )],
        "an entry without a signature or `{{.namespace}}` documents a constant"
    );
}

#[test]
fn a_function_written_in_frost_is_checked_against_its_arity() {
    let function = frost_function("fn a, b -> a");
    let extension = || calls(|calls| calls.value("first", function.clone()));
    assert_eq!(
        problems(&signed("first", &["calls.first(a, b)"]), extension()),
        []
    );
    assert_eq!(
        problems(&signed("first", &["calls.first(a)"]), extension()),
        [at("first", misfit("calls.first(a)", Arity::Exact(2)))]
    );
}

/// The Function that the Frost source `function` evaluates to.
fn frost_function(function: &str) -> Value {
    let output = compile_in_scope("fixture", function, CompilerOptions::new(), &[])
        .unwrap_or_else(|errors| panic!("the function compiles:\n{}", errors.render_narrated()));
    let closure = output
        .code
        .close(Vec::<(String, Value)>::new())
        .expect("the function captures nothing");
    let result = Vm::factory()
        .build(closure)
        .run()
        .unwrap_or_else(|error| panic!("the function runs: {}", error.into_error().message()));
    let function = result.tail().clone();
    assert!(
        matches!(function, Value::Closure(_)),
        "a Frost-written Function is a Closure: {function:?}"
    );
    function
}

#[test]
fn a_signature_on_an_entry_for_anything_but_a_function_fails() {
    let extension = || {
        calls(|calls| {
            calls
                .value("limit", Value::Int(3))
                .value("token", Value::opaque(Token))
                .module("tools", |tools| tools.function(spin_frost()))
        })
    };
    let body = [
        signed("limit", &["calls.limit()"]),
        signed("token", &["calls.token()"]),
        signed("tools", &["calls.tools(n)"]),
        signed("tools.spin", &["calls.tools.spin(n)"]),
    ]
    .join("\n");
    let on = |actual| Problem::KindMismatch {
        documented: ItemKind::Function,
        actual,
    };
    assert_eq!(
        problems(&body, extension()),
        [
            at("limit", on(ItemKind::Constant)),
            // An Opaque is a constant.
            at("token", on(ItemKind::Constant)),
            at("tools", on(ItemKind::Namespace)),
        ],
        "a constant, an Opaque, and a namespace have no signature"
    );
}

#[test]
fn a_constant_opaque_or_namespace_has_no_signature() {
    let extension = calls(|calls| {
        calls
            .value("limit", Value::Int(3))
            .value("token", Value::opaque(Token))
            .module("tools", |tools| tools.function(spin_frost()))
    });
    let body = format!(
        r"## `limit`

A constant.

## `token`

An Opaque.

## `tools` {{.namespace}}

A namespace.

{}",
        signed("tools.spin", &["calls.tools.spin(n)"])
    );
    assert_eq!(problems(&body, extension), []);
}

#[test]
fn a_namespace_mark_on_an_entry_for_anything_but_a_namespace_fails() {
    let extension = calls(|calls| {
        calls
            .value("limit", Value::Int(3))
            .value("token", Value::opaque(Token))
    });
    let body = r"## `limit` {.namespace}

A constant.

## `token` {.namespace}

An Opaque.
";
    let on = |actual| Problem::KindMismatch {
        documented: ItemKind::Namespace,
        actual,
    };
    assert_eq!(
        problems(body, extension),
        [
            at("limit", on(ItemKind::Constant)),
            at("token", on(ItemKind::Constant)),
        ],
        "only a Map is a namespace"
    );
    let marked_function = r"## `pair` {.namespace}

Adds two numbers.
";
    assert_eq!(
        problems(marked_function, calls(with_pair)),
        [at("pair", on(ItemKind::Function))],
        "a Function is no namespace"
    );
}

#[test]
fn a_namespace_documented_without_its_mark_fails() {
    let body = format!(
        r"## `tools`

A namespace.

{}",
        signed("tools.spin", &["calls.tools.spin(n)"])
    );
    assert_eq!(
        problems(&body, calls(with_tools)),
        [at(
            "tools",
            Problem::KindMismatch {
                documented: ItemKind::Constant,
                actual: ItemKind::Namespace,
            }
        )],
        "an entry for a Map is marked `{{.namespace}}`"
    );
}

#[test]
fn a_signature_calling_another_path_fails() {
    let mismatch = |written: &str| Problem::SignaturePathMismatch {
        written: written.to_string(),
        expected: "calls.pair".to_string(),
    };
    for written in ["pair", "ext.calls.pair", "other.pair", "calls.pair.x"] {
        let line = format!("{written}(a, b)");
        assert_eq!(
            problems(&signed("pair", &[&line]), calls(with_pair)),
            [at("pair", mismatch(written))],
            "an item of a module is called by the module's name and its path, not `{written}`"
        );
    }
}

#[test]
fn a_signature_calling_another_path_is_checked_against_the_arity_too() {
    assert_eq!(
        problems(&signed("pair", &["pair(a)"]), calls(with_pair)),
        [
            at(
                "pair",
                Problem::SignaturePathMismatch {
                    written: "pair".to_string(),
                    expected: "calls.pair".to_string(),
                }
            ),
            at("pair", misfit("pair(a)", Arity::Exact(2))),
        ]
    );
}

#[test]
fn an_item_of_a_namespace_is_called_through_the_module_in_its_own_document() {
    let body = signed("tools.spin", &["calls.tools.spin(n)"]);
    assert_eq!(problems(&body, calls(with_tools)), []);
}

#[test]
fn an_item_in_a_namespace_s_document_is_called_through_the_namespace() {
    let namespace_docs = |line: &str| {
        MarkdownSource::new(
            "calls.tools",
            "the tools docs",
            format!(
                r"# Tools

Tools.

{}",
                signed("tools.spin", &[line])
            ),
        )
    };
    let checked = check_extension(
        &[own_docs(""), namespace_docs("tools.spin(n)")],
        [calls(with_tools)],
    );
    assert_eq!(checked, Ok(()), "the namespace is bound by its own name");

    let failures = check_extension(
        &[own_docs(""), namespace_docs("calls.tools.spin(n)")],
        [calls(with_tools)],
    )
    .expect_err("the module's name is not bound in a namespace's document");
    let found: Vec<(Location, Problem)> = failures
        .failures()
        .iter()
        .map(|failure| (failure.location.clone(), failure.problem.clone()))
        .collect();
    assert_eq!(
        found,
        [(
            Location {
                document: DocumentId::Namespace {
                    module: "ext.calls".to_string(),
                    namespace: "tools".to_string(),
                },
                item: Some("tools.spin".to_string()),
            },
            Problem::SignaturePathMismatch {
                written: "calls.tools.spin".to_string(),
                expected: "tools.spin".to_string(),
            }
        )]
    );
}

#[test]
fn a_member_of_a_type_holding_no_function_is_checked_only_for_its_path() {
    // `shape` names no namespace of the module: no Function is known at `shape.scale`.
    let shape = |lines: &[&str]| {
        format!(
            r"{}
## `shape` {{.type}}

A shape.

### `shape.scale`

Scales it.

```frost signature
{}
```
",
            signed("pair", &["calls.pair(a, b)"]),
            lines.join("\n")
        )
    };
    assert_eq!(
        problems(
            &shape(&[
                "shape.scale()",
                "shape.scale(x, y, ...more)",
                "shape.scale(factor)"
            ]),
            calls(with_pair)
        ),
        [],
        "any forms pass"
    );
    assert_eq!(
        problems(&shape(&["calls.shape.scale(factor)"]), calls(with_pair)),
        [at(
            "shape.scale",
            Problem::SignaturePathMismatch {
                written: "calls.shape.scale".to_string(),
                expected: "shape.scale".to_string(),
            }
        )],
        "a member is called by its own path"
    );
}

#[test]
fn a_member_of_a_type_named_like_a_namespace_is_checked_against_its_function() {
    // The type `tools` is named like the namespace holding `spin`, as a closure bundle the module holds.
    let tools = |lines: &[&str]| {
        format!(
            r"## `tools` {{.type}}

Tools.

### `tools.spin`

Spins.

```frost signature
{}
```
",
            lines.join("\n")
        )
    };
    assert_eq!(problems(&tools(&["tools.spin(n)"]), calls(with_tools)), []);
    assert_eq!(
        problems(&tools(&["tools.spin(n, m)"]), calls(with_tools)),
        [at(
            "tools.spin",
            misfit("tools.spin(n, m)", Arity::Exact(1))
        )]
    );
}

#[test]
fn a_plain_value_documented_as_a_held_bundle_s_member_fails() {
    // The namespace `tools` holds a plain value, `tools.limit`, which no member of the type `tools` can document,
    // since every member has a signature.
    let extension = calls(|calls| {
        calls.module("tools", |tools| {
            tools.function(spin_frost()).value("limit", Value::Int(3))
        })
    });
    let body = r"## `tools` {.type}

Tools.

### `tools.spin`

Spins.

```frost signature
tools.spin(n)
```

### `tools.limit`

The most spins.

```frost signature
tools.limit()
```
";
    let mismatch = Problem::KindMismatch {
        documented: ItemKind::Function,
        actual: ItemKind::Constant,
    };
    assert_eq!(
        problems(body, extension),
        [at("tools.limit", mismatch.clone())]
    );
    let message = mismatch.to_string();
    assert!(
        message.ends_with("and sits outside any type"),
        "the failure says the constant's entry is not a member: {message}"
    );
}

#[test]
fn signatures_are_checked_under_sections() {
    let body = r"## Arithmetic

### `pair`

Adds two numbers.

```frost signature
calls.pair(a)
```
";
    assert_eq!(
        problems(body, calls(with_pair)),
        [at("pair", misfit("calls.pair(a)", Arity::Exact(2)))]
    );
}

// -- Failures, as read --

#[test]
fn each_kind_and_signature_failure_reads_as_its_problem() {
    let cases = [
        (
            Problem::KindMismatch {
                documented: ItemKind::Constant,
                actual: ItemKind::Function,
            },
            "the entry documents a constant, having neither a signature nor `{.namespace}`, \
             but the item is a Function, whose entry has a `frost signature` fence after its summary",
        ),
        (
            Problem::KindMismatch {
                documented: ItemKind::Function,
                actual: ItemKind::Constant,
            },
            "the entry documents a Function, having a `frost signature` fence after its summary, \
             but the item is a constant, whose entry has neither a signature nor `{.namespace}`, \
             and sits outside any type",
        ),
        (
            Problem::KindMismatch {
                documented: ItemKind::Function,
                actual: ItemKind::Namespace,
            },
            "the entry documents a Function, having a `frost signature` fence after its summary, \
             but the item is a namespace, whose entry has `{.namespace}` on its heading, \
             and sits outside any type",
        ),
        (
            Problem::KindMismatch {
                documented: ItemKind::Namespace,
                actual: ItemKind::Constant,
            },
            "the entry documents a namespace, having `{.namespace}` on its heading, \
             but the item is a constant, whose entry has neither a signature nor `{.namespace}`, \
             and sits outside any type",
        ),
        (
            Problem::SignaturePathMismatch {
                written: "pair".to_string(),
                expected: "calls.pair".to_string(),
            },
            "the signature calls `pair`, but the examples call the entry `calls.pair`",
        ),
        (
            misfit("f(a)", Arity::Exact(2)),
            "the signature line `f(a)` does not fit the Function, which takes exactly 2 arguments: \
             every line has 2 names and no rest",
        ),
        (
            misfit("f()", Arity::Exact(1)),
            "the signature line `f()` does not fit the Function, which takes exactly 1 argument: \
             every line has 1 name and no rest",
        ),
        (
            misfit("f()", Arity::Between(1, 3)),
            "the signature line `f()` does not fit the Function, which takes 1 to 3 arguments: \
             every line has 1 to 3 names and no rest",
        ),
        (
            misfit("f(a, b, ...c)", Arity::AtLeast(1)),
            "the signature line `f(a, b, ...c)` does not fit the Function, which takes at least 1 argument: \
             a line without a rest has at least 1 name, and one with a rest exactly 1 before it",
        ),
        (
            lacks(3, false, Arity::Between(1, 3)),
            "the signature has no line of 3 names, which the Function, taking 1 to 3 arguments, calls for",
        ),
        (
            lacks(1, true, Arity::AtLeast(1)),
            "the signature has no line of 1 name then a rest, which the Function, taking at least 1 argument, calls for",
        ),
        (
            lacks(0, true, Arity::AtLeast(0)),
            "the signature has no line of 0 names then a rest, which the Function, taking any number of arguments, calls for",
        ),
    ];
    for (problem, expected) in cases {
        assert_eq!(problem.to_string(), expected, "{problem:?}");
    }
}

#[test]
fn a_signature_failure_reads_with_its_origin_and_entry() {
    let unsigned = r"## `pair`

Adds two numbers.
";
    let error = check_extension(&[own_docs(unsigned)], [calls(with_pair)])
        .expect_err("the Function has no signature");
    assert_eq!(
        error.to_string(),
        r"the documentation fails 1 check:
the calls docs: `ext.calls`, at `pair`: the entry documents a constant, having neither a signature nor `{.namespace}`, but the item is a Function, whose entry has a `frost signature` fence after its summary"
    );
}

// -- Rendering --

#[test]
fn a_book_shows_a_signature_as_plain_code() {
    let docs = vec![own_docs(&signed(
        "gather",
        &["calls.gather(first)", "calls.gather(first, ...more)"],
    ))];
    let importer = ImporterBuilder::new()
        .with_extension(calls(with_gather).with_docs(docs))
        .expect("an empty importer accepts any extension")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles");
    let book = mdbook::render(&set, "Calls", "calls");
    let (_, page) = book
        .files()
        .find(|(path, _)| *path == "src/ext/calls.md")
        .expect("the book has the extension's page");
    let expected = r"## `gather` {#item.gather}

What it does.

```
calls.gather(first)
calls.gather(first, ...more)
```
";
    assert!(
        page.ends_with(expected),
        "the signature is a code block marked with no language, its lines as written:\n{page}"
    );
}

// -- Checking across several configurations --

/// A native named `name`, declared with `arity` by hand (the binding macros give no such arity), returning Null.
fn declared(name: &'static str, arity: Arity) -> Value {
    Value::native(name, arity, |_, _| Ok(Value::Null))
}

/// The item and problem of each failure of checking an own document of `body` against each of `configurations`.
fn problems_across<const N: usize>(
    body: &str,
    configurations: [Extension; N],
) -> Vec<(Option<String>, Problem)> {
    let Err(error) = check_extension(&[own_docs(body)], configurations) else {
        return Vec::new();
    };
    error
        .failures()
        .iter()
        .map(|failure| (failure.location.item.clone(), failure.problem.clone()))
        .collect()
}

#[test]
fn where_configurations_differ_in_arity_the_first_holding_the_function_decides() {
    let one = || calls(|calls| calls.value("pick", declared("pick", Arity::Exact(1))));
    let two = || calls(|calls| calls.value("pick", declared("pick", Arity::Exact(2))));
    assert_eq!(
        problems_across(&signed("pick", &["calls.pick(a, b)"]), [one(), two()]),
        [at("pick", misfit("calls.pick(a, b)", Arity::Exact(1)))],
        "checked against the first configuration's arity, though the second's fits"
    );
    assert_eq!(
        problems_across(&signed("pick", &["calls.pick(a)"]), [one(), two()]),
        [],
        "the first configuration's arity fits"
    );
}

#[test]
fn a_function_only_in_a_later_configuration_needs_a_signature() {
    let without = calls(with_pair);
    let with = calls(|calls| with_span(with_pair(calls)));
    let body = format!(
        "{}\n## `span`\n\nWhat it does.\n",
        signed("pair", &["calls.pair(a, b)"])
    );
    assert_eq!(
        problems_across(&body, [without, with]),
        [at(
            "span",
            Problem::KindMismatch {
                documented: ItemKind::Constant,
                actual: ItemKind::Function,
            }
        )]
    );
}

#[test]
fn an_item_s_kind_and_arity_come_from_the_same_configuration() {
    // A constant in the first configuration, a Function in the second: the first decides, so it is a constant,
    // whose entry needs no signature, and may not have one.
    let constant = || calls(|calls| calls.value("pick", Value::Int(1)));
    let function = || calls(|calls| calls.value("pick", declared("pick", Arity::Exact(1))));
    assert_eq!(
        problems_across("## `pick`\n\nWhat it is.\n", [constant(), function()]),
        [],
        "a constant's entry needs no signature"
    );
    assert_eq!(
        problems_across(
            &signed("pick", &["calls.pick(a)"]),
            [constant(), function()]
        ),
        [at(
            "pick",
            Problem::KindMismatch {
                documented: ItemKind::Function,
                actual: ItemKind::Constant,
            }
        )],
        "a constant's entry may not have a signature"
    );
}

#[test]
fn a_range_of_one_count_calls_for_its_line_once() {
    let extension = calls(|calls| calls.value("both", declared("both", Arity::Between(2, 2))));
    assert_eq!(
        problems(&signed("both", &["calls.both(a)"]), extension),
        [
            at("both", misfit("calls.both(a)", Arity::Between(2, 2))),
            at("both", lacks(2, false, Arity::Between(2, 2))),
        ],
        "the missing line of two names is reported once, as both the shortest and the longest"
    );
}
