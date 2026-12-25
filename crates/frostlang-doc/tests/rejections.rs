//! Markdown the documentation format rejects: each case's error and where it points.
//!
//! Most cases are a module's body, after a preamble giving it a title and a summary.
//! Such a case's expected line counts from the body's first line, as line 1.

use frostlang::{DocSetInput, MarkdownSource, ModuleMarkdown};
use frostlang_doc::{DocSet, Problem};

use crate::geometry::failures;

/// The lines before each case's body, giving it a title and a summary.
const PREAMBLE: &str = r"# Title

Summary.

";

/// One rejected document: what it is, and the error it must give.
struct Rejection {
    name: &'static str,
    markdown: String,
    /// A fragment the error's message contains.
    fragment: &'static str,
    /// The line the error points to, counted in the whole document.
    line: u32,
    column: u32,
}

/// A case whose Markdown is the whole document, its error pointing to `line` of the document.
fn whole(
    name: &'static str,
    markdown: &str,
    fragment: &'static str,
    line: u32,
    column: u32,
) -> Rejection {
    Rejection {
        name,
        markdown: markdown.to_string(),
        fragment,
        line,
        column,
    }
}

/// A case whose Markdown is a body after the preamble, its error pointing to `line` of the body.
fn in_body(
    name: &'static str,
    body: &str,
    fragment: &'static str,
    line: u32,
    column: u32,
) -> Rejection {
    let preamble_lines = u32::try_from(PREAMBLE.lines().count()).expect("the preamble is short");
    Rejection {
        name,
        markdown: format!("{PREAMBLE}{body}"),
        fragment,
        line: preamble_lines + line,
        column,
    }
}

/// Checks that a set of each case's Markdown, added to its input by `add`, fails with each case's error, and nothing else.
fn check(cases: &[Rejection], add: impl Fn(DocSetInput, MarkdownSource) -> DocSetInput) {
    let sources = cases.iter().enumerate().map(|(index, case)| {
        MarkdownSource::new(format!("case_{index}"), case.name, case.markdown.clone())
    });
    let input = sources.fold(DocSetInput::new(), add);
    let failures = failures(DocSet::build(&input));
    let failing: Vec<String> = failures
        .iter()
        .map(|failure| failure.origin.to_string())
        .collect();
    let names: Vec<&str> = cases.iter().map(|case| case.name).collect();
    assert_eq!(
        failing, names,
        "each case, and nothing else, fails once: {failures:?}"
    );
    for (case, failure) in cases.iter().zip(&failures) {
        let Problem::Invalid {
            line,
            column,
            message,
        } = &failure.problem
        else {
            panic!(
                "case `{}` is rejected as invalid, not as {failure:?}",
                case.name
            );
        };
        assert!(
            message.contains(case.fragment),
            "case `{}`: the message {message:?} names {:?}",
            case.name,
            case.fragment
        );
        assert_eq!(
            (*line, *column),
            (case.line, case.column),
            "case `{}`: the error ({message}) points to the line and column of the problem",
            case.name
        );
    }
}

/// Adds `docs` to `input` as a module's document.
fn as_module(input: DocSetInput, docs: MarkdownSource) -> DocSetInput {
    input.with_extension(ModuleMarkdown::new(docs))
}

/// Adds `docs` to `input` as a page.
fn as_page(input: DocSetInput, docs: MarkdownSource) -> DocSetInput {
    input.with_host_pages([docs])
}

#[test]
fn a_malformed_document_is_rejected() {
    check(
        &[
            whole("empty", "", "begins with its title", 1, 1),
            whole("no title", "Summary.\n", "begins with its title", 1, 1),
            whole(
                "level-2 title",
                r"## Title

Summary.
",
                "begins with its title",
                1,
                1,
            ),
            whole(
                "formatted title",
                r"# A *b*

Summary.
",
                "plain text",
                1,
                1,
            ),
            whole(
                "title attribute",
                r"# Title {#id}

Summary.
",
                "no attributes",
                1,
                1,
            ),
            whole(
                "empty title",
                r"#

Summary.
",
                "not empty",
                1,
                1,
            ),
            whole(
                "no summary",
                r"# Title

## Section
",
                "summary paragraph must follow the title",
                1,
                1,
            ),
            whole(
                "second title",
                r"# Title

Summary.

# Again
",
                "only one `#` heading",
                5,
                1,
            ),
        ],
        as_module,
    );
}

#[test]
fn a_misplaced_heading_is_rejected() {
    check(
        &[
            in_body(
                "skipped level",
                r"## Two

#### Four
",
                "must be under a level-3",
                3,
                1,
            ),
            in_body("empty heading", "##\n", "not empty", 1, 1),
            in_body(
                "heading id",
                "## Section {#id}\n",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "other class",
                "## Section {.other}\n",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "heading in a list",
                "- ## In a list\n",
                "a list item holds no heading",
                1,
                3,
            ),
        ],
        as_module,
    );
}

#[test]
fn a_misplaced_entry_or_type_is_rejected() {
    check(
        &[
            in_body(
                "entry in an entry",
                r"## `a`

A.

### `b`

B.
",
                "holds no other entry",
                5,
                1,
            ),
            in_body(
                "bad path",
                r"## `a..b`

A.
",
                "names separated by `.`",
                1,
                1,
            ),
            in_body(
                "keyword path",
                r"## `if`

A.
",
                "names separated by `.`",
                1,
                1,
            ),
            in_body(
                "no entry summary",
                r"## `a`

- A list.
",
                "summary paragraph must follow an entry",
                1,
                1,
            ),
            in_body(
                "unnamed type",
                r"## Shape {.type}

A.
",
                "a type's heading is its name",
                1,
                1,
            ),
            in_body(
                "dotted type",
                r"## `a.b` {.type}

A.
",
                "a type's name is one name",
                1,
                1,
            ),
            in_body(
                "no type summary",
                r"## `rng` {.type}

### `rng.int`

An Int.
",
                "summary paragraph must follow a type",
                1,
                1,
            ),
            in_body(
                "foreign member",
                r"## `rng` {.type}

A.

### `int`

An Int.
",
                "path beginning `rng.`",
                5,
                1,
            ),
            in_body(
                "member prefix only",
                r"## `rng` {.type}

A.

### `rngx.int`

An Int.
",
                "path beginning `rng.`",
                5,
                1,
            ),
            in_body(
                "type in a type",
                r"## `rng` {.type}

A.

### `inner` {.type}

B.
",
                "belongs to a module",
                5,
                1,
            ),
            in_body(
                "type in an entry",
                r"## `a`

A.

### `inner` {.type}

B.
",
                "belongs to a module",
                5,
                1,
            ),
        ],
        as_module,
    );
}

#[test]
fn an_entry_whose_kind_is_unclear_or_wrong_for_its_place_is_rejected() {
    check(
        &[
            in_body(
                "signature on a namespace",
                r"## `units` {.namespace}

Units.

```frost signature
units()
```
",
                "documents a namespace, which has no signature",
                5,
                1,
            ),
            in_body(
                "member without a signature",
                r"## `rng` {.type}

A generator.

### `rng.int`

An Int.
",
                "a member of the type `rng` is a method",
                5,
                1,
            ),
            in_body(
                "member marked as a namespace",
                r"## `rng` {.type}

A generator.

### `rng.parts` {.namespace}

Its parts.
",
                "a member of the type `rng` is a method",
                5,
                1,
            ),
            in_body(
                "namespace mark on a section",
                r"## Units {.namespace}

Units.
",
                "`{.namespace}` marks an entry",
                1,
                1,
            ),
            in_body(
                "namespace and type marks together",
                r"## `rng` {.type .namespace}

A generator.
",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "one-character token after the namespace class",
                r"## `units` {.namespace x}

Units.
",
                "only attribute is `{.type}`",
                1,
                1,
            ),
        ],
        as_module,
    );
}

#[test]
fn a_page_with_an_entry_or_type_is_rejected() {
    check(
        &[
            in_body(
                "entry",
                r"## Section

### `seed`

A.
",
                "a page documents no entries",
                3,
                1,
            ),
            in_body(
                "type",
                r"## `rng` {.type}

A.
",
                "a page documents no types",
                1,
                1,
            ),
            in_body(
                "namespace entry",
                r"## `units` {.namespace}

A.
",
                "a page documents no entries",
                1,
                1,
            ),
        ],
        as_page,
    );
}

#[test]
fn an_unsupported_construct_is_rejected() {
    check(
        &[
            in_body("html block", "<div>x</div>\n", "raw HTML", 1, 1),
            in_body("inline html", "a <b>x</b>\n", "raw HTML", 1, 3),
            in_body("image", "an ![image](x.png)\n", "an image", 1, 4),
            in_body("block quote", "> quoted\n", "a block quote", 1, 1),
            in_body("rule", "***\n", "a horizontal rule", 1, 1),
            in_body("indented code", "    code\n", "fenced", 1, 5),
            in_body(
                "hard break",
                r"one\
two
",
                "a hard line break",
                1,
                4,
            ),
            in_body(
                "link title",
                "[a](https://example.com \"t\")\n",
                "no title",
                1,
                1,
            ),
            in_body("email autolink", "<someone@example.com>\n", "mailto", 1, 1),
            in_body("numbered from 3", "3. three\n", "starts at 1", 1, 1),
            in_body("empty frost path", "[a](frost:)\n", "names a path", 1, 1),
            in_body(
                "empty disambiguated path",
                "[a](frost:type@)\n",
                "names a path",
                1,
                1,
            ),
            in_body(
                "unknown disambiguator",
                "[`kind@x`]\n",
                "`kind@` is no disambiguator",
                1,
                1,
            ),
        ],
        as_module,
    );
}

#[test]
fn a_malformed_example_is_rejected() {
    check(
        &[
            in_body(
                "no expectation",
                r"```frost
1
```
",
                "ends with its `#=` expectation",
                1,
                1,
            ),
            in_body(
                "expectation mid-example",
                r"```frost
#= {result: 1}
1
```
",
                "must be the last lines",
                1,
                1,
            ),
            in_body(
                "only an expectation",
                r"```frost
#= {result: 1}
```
",
                "has code before",
                1,
                1,
            ),
            in_body(
                "illustrative with expectation",
                r"```frost illustrative
1
#= {result: 1}
```
",
                "no `#=` expectation",
                1,
                1,
            ),
            in_body(
                "frost with a word",
                r"```frost tested
1
```
",
                "not `frost tested`",
                1,
                1,
            ),
            in_body(
                "two words",
                r"```two words
x
```
",
                "not `two words`",
                1,
                1,
            ),
        ],
        as_module,
    );
}

/// A case whose body is the entry `f` with a signature fence holding `lines`,
/// its error pointing to `line` of the fence's content, from 1, or to the fence for 0.
fn signature_case(name: &'static str, lines: &str, fragment: &'static str, line: u32) -> Rejection {
    let body = format!(
        r"## `f`

F.

```frost signature
{lines}
```
"
    );
    // The fence opens on the body's fifth line.
    in_body(name, &body, fragment, 5 + line, 1)
}

#[test]
fn a_malformed_signature_is_rejected() {
    check(
        &[
            signature_case("empty", "", "at least one line", 0),
            signature_case(
                "blank line between forms",
                "f(a)\n\nf(a, b)",
                "no blank lines",
                2,
            ),
            signature_case("blank last line", "f(a)\n", "no blank lines", 2),
            signature_case("whitespace line", "f(a)\n  ", "no blank lines", 2),
            signature_case("no parentheses", "f", "a signature line is a path", 1),
            signature_case("unclosed", "f(a", "a signature line is a path", 1),
            signature_case("text after", "f(a) # one", "a signature line is a path", 1),
            signature_case("trailing space", "f(a) ", "a signature line is a path", 1),
            signature_case(
                "leading space",
                " f(a)",
                "path is names separated by `.`",
                1,
            ),
            signature_case(
                "no space after comma",
                "f(a,b)",
                "a signature line is a path",
                1,
            ),
            signature_case(
                "space before comma",
                "f(a , b)",
                "a signature line is a path",
                1,
            ),
            signature_case("padded list", "f( a )", "a signature line is a path", 1),
            signature_case("trailing comma", "f(a, )", "a signature line is a path", 1),
            signature_case("empty name", "f(, a)", "a signature line is a path", 1),
            signature_case("default", "f(a = 1)", "a signature line is a path", 1),
            signature_case("pattern", "f([a, b])", "a signature line is a path", 1),
            signature_case("nested call", "f(g(a))", "a signature line is a path", 1),
            signature_case("keyword name", "f(if)", "a signature line is a path", 1),
            signature_case("keyword rest", "f(...if)", "a signature line is a path", 1),
            signature_case("bare rest", "f(...)", "a signature line is a path", 1),
            signature_case("spaced rest", "f(... a)", "a signature line is a path", 1),
            signature_case("dollar name", "f($)", "a signature line is a path", 1),
            signature_case("rest first", "f(...a, b)", "only the last name", 1),
            signature_case("two rests", "f(...a, ...b)", "only the last name", 1),
            signature_case("repeated name", "f(a, a)", "`a` appears twice", 1),
            signature_case(
                "rest repeating a name",
                "f(a, ...a)",
                "`a` appears twice",
                1,
            ),
            signature_case("empty path", "(a)", "path is names separated by `.`", 1),
            signature_case("bad path", "a..b(a)", "path is names separated by `.`", 1),
            signature_case("keyword path", "if(a)", "path is names separated by `.`", 1),
            signature_case(
                "keyword in path",
                "a.if(a)",
                "path is names separated by `.`",
                1,
            ),
            signature_case(
                "two paths",
                "f(a)\ng(a, b)",
                "calls the same path: `f`, then `g`",
                2,
            ),
            signature_case(
                "repeated line",
                "f(a)\nf(a, b)\nf(a)",
                "`f(a)` appears twice",
                3,
            ),
        ],
        as_module,
    );
}

#[test]
fn a_misplaced_signature_is_rejected() {
    const MISPLACED: &str = "the first block after an entry's summary";
    check(
        &[
            in_body(
                "after a paragraph",
                r"## `f`

F.

More.

```frost signature
f(a)
```
",
                MISPLACED,
                7,
                1,
            ),
            in_body(
                "after an example",
                r"## `f`

F.

```frost illustrative
f(1)
```

```frost signature
f(a)
```
",
                MISPLACED,
                9,
                1,
            ),
            in_body(
                "a second signature",
                r"## `f`

F.

```frost signature
f(a)
```

```frost signature
f(a, b)
```
",
                MISPLACED,
                9,
                1,
            ),
            in_body(
                "in a section of an entry",
                r"## `f`

F.

### Forms

```frost signature
f(a)
```
",
                MISPLACED,
                7,
                1,
            ),
            in_body(
                "in a list of an entry",
                r"## `f`

F.

- The forms:

  ```frost signature
  f(a)
  ```
",
                MISPLACED,
                7,
                3,
            ),
            in_body(
                "in the module's body",
                r"```frost signature
f(a)
```
",
                MISPLACED,
                1,
                1,
            ),
            in_body(
                "in a section",
                r"## Forms

```frost signature
f(a)
```
",
                MISPLACED,
                3,
                1,
            ),
            in_body(
                "in a type's body",
                r"## `rng` {.type}

A generator.

```frost signature
rng(a)
```
",
                MISPLACED,
                5,
                1,
            ),
            in_body(
                "unclosed",
                r"## `f`

F.

```frost signature
f(a)
",
                "closed by a matching fence line",
                5,
                1,
            ),
            in_body(
                "info string spaced",
                r"## `f`

F.

```frost  signature
f(a)
```
",
                "not `frost  signature`",
                5,
                1,
            ),
        ],
        as_module,
    );
    check(
        &[in_body(
            "in a page",
            r"```frost signature
f(a)
```
",
            MISPLACED,
            1,
            1,
        )],
        as_page,
    );
}

#[test]
fn a_malformed_expectation_is_rejected() {
    // An example of `1` whose expectation is `expectation`.
    let example = |expectation: &str| {
        format!(
            r"```frost
1
#= {expectation}
```
"
        )
    };
    check(
        &[
            in_body(
                "does not compile",
                &example("{result:"),
                "does not compile",
                1,
                1,
            ),
            in_body(
                "unbound name",
                &example("{result: nowhere}"),
                "`nowhere` is not defined",
                1,
                1,
            ),
            in_body(
                "expectation raises",
                &example("{result: 1 / 0}"),
                "raises an error",
                1,
                1,
            ),
            in_body(
                "not a Map",
                &example("[1]"),
                "an expectation is a Map",
                1,
                1,
            ),
            in_body(
                "empty Map",
                &example("{}"),
                "one of `result` and `raises` is needed",
                1,
                1,
            ),
            in_body(
                "printed alone",
                &example("{printed: ['a']}"),
                "one of `result` and `raises` is needed",
                1,
                1,
            ),
            in_body(
                "unknown key",
                &example("{result: 1, exports: {}}"),
                r#"the key "exports""#,
                1,
                1,
            ),
            in_body("Int key", &example("{[1]: 1}"), "the key 1", 1, 1),
            in_body(
                "result and raises",
                &example("{result: 1, raises: 'x'}"),
                "not both",
                1,
                1,
            ),
            in_body(
                "raises not text",
                &example("{raises: 1}"),
                "`raises` is a String",
                1,
                1,
            ),
            in_body(
                "raises empty",
                &example("{raises: []}"),
                "`raises` is a String",
                1,
                1,
            ),
            in_body(
                "blank fragment",
                &example("{raises: ' '}"),
                "none of them blank",
                1,
                1,
            ),
            in_body(
                "blank fragment in an Array",
                &example("{raises: ['zero', '']}"),
                "none of them blank",
                1,
                1,
            ),
            in_body(
                "printed not Strings",
                &example("{result: 1, printed: [1]}"),
                "`printed` is an Array of Strings",
                1,
                1,
            ),
            in_body(
                "printed not an Array",
                &example("{result: 1, printed: 'a'}"),
                "`printed` is an Array of Strings",
                1,
                1,
            ),
            in_body(
                "a Function",
                &example("{result: [fn -> 1]}"),
                "is plain data",
                1,
                1,
            ),
            // Limits stop a mistaken expectation rather than letting it hang the tool reading it.
            in_body(
                "endless recursion",
                &example("{result: (fn f(n) -> 1 + f(n))(0)}"),
                "raises an error",
                1,
                1,
            ),
            in_body(
                "endless tail calls",
                &example("{result: (fn f(n) -> f(n))(0)}"),
                "raises an error",
                1,
                1,
            ),
        ],
        as_module,
    );
}

#[test]
fn a_construct_the_parser_would_silently_alter_is_rejected() {
    check(
        &[
            in_body(
                "unclosed fence",
                r"```toml
a = 1

## `seed`

A.
",
                "closed by a matching fence",
                1,
                1,
            ),
            in_body(
                "fence closed too short",
                r"````
x
```
",
                "closed by a matching fence",
                1,
                1,
            ),
            in_body(
                "extra table cell",
                r"| a | b |
| - | - |
| 1 | 2 | 3 |
",
                "no more cells than its header",
                3,
                11,
            ),
            in_body(
                "unescaped pipe in a cell",
                r"| a |
| - |
| Int | Float |
",
                "no more cells than its header",
                3,
                9,
            ),
            in_body(
                "empty heading attributes",
                "## The empty Map {}\n",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "one-character heading attribute",
                "## Sets {x}\n",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "empty attributes on an entry",
                r"## `seed` {}

A.
",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            whole(
                "empty attributes on a title",
                r"# Title {}

Summary.
",
                "no attributes",
                1,
                1,
            ),
            in_body(
                "empty attributes before a closing sequence",
                "## Sets {} ##\n",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "empty attributes on a setext heading",
                r"Sets {}
---
",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "one-character token after the type class",
                r"## `rng` {.type x}

A.
",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "one-character token before the type class",
                r"## `rng` {x .type}

A.
",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "one-character id beside the type class",
                r"## `rng` {.type #}

A.
",
                "only attribute is `{.type}`",
                1,
                1,
            ),
            in_body(
                "footnote",
                r"A[^1].

[^1]: Note.
",
                "a footnote",
                1,
                2,
            ),
            in_body("footnote definition", "[^1]: Note.\n", "a footnote", 1, 1),
            in_body(
                "reference definition",
                r"[text][ref]

[ref]: https://example.com
",
                "written inline",
                3,
                1,
            ),
            in_body(
                "unused reference definition",
                r"Text.

[ref]: https://example.com
",
                "written inline",
                3,
                1,
            ),
        ],
        as_module,
    );
}

#[test]
fn an_item_documented_twice_is_rejected() {
    check(
        &[
            in_body(
                "entry",
                r"## `seed`

A.

## `seed`

B.
",
                "the entry `seed` is documented twice",
                5,
                1,
            ),
            in_body(
                "entry in another section",
                r"## One

### `seed`

A.

## Two

### `seed`

B.
",
                "the entry `seed` is documented twice",
                9,
                1,
            ),
            in_body(
                "type",
                r"## `rng` {.type}

A.

## `rng` {.type}

B.
",
                "the type `rng` is documented twice",
                5,
                1,
            ),
        ],
        as_module,
    );
}

/// The fragment of the error for a section named as another of its document already is.
const SECTION_NAMED_TWICE: &str = "another section of the document is named";

#[test]
fn a_section_named_as_another_of_its_document_is_rejected() {
    // Each error names the name the two headings make.
    let cases = [
        in_body(
            "same heading",
            r"## Text

A.

## Text

B.
",
            "another section of the document is named `text`",
            5,
            1,
        ),
        in_body(
            "headings differing in case and punctuation",
            r"## Writing text

A.

### Writing: *text*!

B.
",
            "another section of the document is named `writing-text`",
            5,
            1,
        ),
        in_body(
            "heading of code making the name of one of text",
            r"## Rest parameters

A.

## `rest` parameters

B.
",
            "another section of the document is named `rest-parameters`",
            5,
            1,
        ),
    ];
    check(&cases, as_page);
    // A module's sections are unique together with those within its entries and types.
    check(
        &[
            in_body(
                "within an entry, as another outside it",
                r"## Notes

A.

## `seed`

Seeds.

### Notes

B.
",
                SECTION_NAMED_TWICE,
                9,
                1,
            ),
            in_body(
                "within two types",
                r"## `rng` {.type}

A generator.

### Errors

A.

## `pen` {.type}

A pen.

### Errors

B.
",
                SECTION_NAMED_TWICE,
                13,
                1,
            ),
        ],
        as_module,
    );
}

#[test]
fn a_malformed_link_to_a_section_is_rejected() {
    check(
        &[
            in_body(
                "no path",
                "[a](frost:#rest-parameters)\n",
                "names its document's path",
                1,
                1,
            ),
            in_body(
                "no name",
                "[a](frost:lang.functions#)\n",
                "followed by a section's name",
                1,
                1,
            ),
            in_body(
                "a disambiguator",
                "Before [a](frost:item@lang.functions#rest-parameters)\n",
                "without a disambiguator",
                1,
                8,
            ),
            in_body(
                "a shortcut",
                "[`lang.functions#rest-parameters`]\n",
                "not as a shortcut",
                1,
                1,
            ),
            in_body(
                "uppercase",
                "[a](frost:lang.functions#Rest-parameters)\n",
                "`Rest-parameters` is no section's name",
                1,
                1,
            ),
            in_body(
                "a space",
                "[a](<frost:lang.functions#rest parameters>)\n",
                "`rest parameters` is no section's name",
                1,
                1,
            ),
            in_body(
                "a doubled `-`",
                "[a](frost:lang.functions#rest--parameters)\n",
                "is no section's name",
                1,
                1,
            ),
            in_body(
                "a leading `-`",
                "[a](frost:lang.functions#-rest)\n",
                "is no section's name",
                1,
                1,
            ),
            in_body(
                "a trailing `-`",
                "[a](frost:lang.functions#rest-)\n",
                "is no section's name",
                1,
                1,
            ),
            in_body(
                "a second `#`",
                "[a](frost:lang.functions#rest#parameters)\n",
                "is no section's name",
                1,
                1,
            ),
            in_body(
                "non-ASCII",
                "[a](frost:lang.functions#caf\u{e9})\n",
                "is no section's name",
                1,
                1,
            ),
        ],
        as_page,
    );
}

#[test]
fn an_error_position_counts_characters_not_bytes() {
    check(
        &[in_body(
            "inline html after multi-byte text",
            "\u{e9} <b>x</b>\n",
            "raw HTML",
            1,
            3,
        )],
        as_module,
    );
}

#[test]
fn an_error_names_its_source_document_line_and_column() {
    let docs = MarkdownSource::new("fixture", "a test", format!("{PREAMBLE}> quoted\n"));
    let failures = failures(DocSet::build(&as_module(DocSetInput::new(), docs)));
    let [failure] = failures.as_slice() else {
        panic!("one failure, not {failures:?}");
    };
    assert_eq!(
        failure.to_string(),
        "a test: `ext.fixture`: line 5, column 1: documentation has no place for a block quote"
    );
}
