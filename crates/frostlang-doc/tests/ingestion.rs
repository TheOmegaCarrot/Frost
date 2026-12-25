//! What each Markdown construct reads as.

use frostlang::Value;
use frostlang_doc::{
    Alignment, Block, CallForm, Disambiguator, DocumentId, Expectation, Inline, ItemKind, Link,
    Outcome, Target,
};

use crate::helpers::{code, extension, paragraph, read_module, read_page, strings, text};

/// The body of a module, `ext.fixture`, whose Markdown is a title, a summary, and then `body`.
fn body(body: &str) -> Vec<Block> {
    read_module("fixture", &format!("# Title\n\nSummary.\n\n{body}")).body
}

/// An expectation of `value` as the result, with nothing said of what is printed.
fn result(value: Value) -> Expectation {
    Expectation {
        outcome: Outcome::Result(value),
        printed: None,
    }
}

// -- The document --

#[test]
fn a_module_has_its_name_title_and_summary() {
    let markdown = r"# Geometry

Shapes and *their* measures.
";
    let module = read_module("geometry", markdown);
    assert_eq!(
        module.name, "geometry",
        "the name is the `MarkdownSource`'s"
    );
    assert_eq!(module.title, "Geometry");
    assert_eq!(
        module.summary,
        [
            text("Shapes and "),
            Inline::Emphasis {
                text: vec![text("their")]
            },
            text(" measures."),
        ]
    );
    assert!(module.body.is_empty());
}

#[test]
fn a_page_has_its_name_title_summary_and_body() {
    let markdown = r"# Matching

How arms are chosen.

## Arms

First match wins.
";
    let page = read_page("matching", markdown);
    assert_eq!(page.name, "matching");
    assert_eq!(page.title, "Matching");
    assert_eq!(page.summary, [text("How arms are chosen.")]);
    assert_eq!(
        page.body,
        [Block::Section {
            title: vec![text("Arms")],
            name: Some("arms".to_string()),
            content: vec![paragraph("First match wins.")],
        }]
    );
}

// -- Headings --

#[test]
fn sections_nest_by_heading_level() {
    let blocks = body(
        r"Before.

## One

In one.

### One A

In one A.

## Two

In two.
",
    );
    assert_eq!(
        blocks,
        [
            paragraph("Before."),
            Block::Section {
                title: vec![text("One")],
                name: Some("one".to_string()),
                content: vec![
                    paragraph("In one."),
                    Block::Section {
                        title: vec![text("One A")],
                        name: Some("one-a".to_string()),
                        content: vec![paragraph("In one A.")],
                    },
                ],
            },
            Block::Section {
                title: vec![text("Two")],
                name: Some("two".to_string()),
                content: vec![paragraph("In two.")],
            },
        ]
    );
}

#[test]
fn a_section_title_may_be_formatted() {
    let blocks = body("## Using `seed`\n");
    assert_eq!(
        blocks,
        [Block::Section {
            title: vec![text("Using "), code("seed")],
            name: Some("using-seed".to_string()),
            content: vec![],
        }]
    );
}

#[test]
fn a_code_span_heading_is_an_entry_with_a_summary_and_body() {
    let blocks = body(
        r"## Generators

### `seed`

A generator from a seed.

More about seeds.

#### Details

Deterministic.

### `ulid.new`

A new ULID.
",
    );
    assert_eq!(
        blocks,
        [Block::Section {
            title: vec![text("Generators")],
            name: Some("generators".to_string()),
            content: vec![
                Block::Entry {
                    path: "seed".to_string(),
                    item_kind: ItemKind::Constant,
                    summary: vec![text("A generator from a seed.")],
                    body: vec![
                        paragraph("More about seeds."),
                        Block::Section {
                            title: vec![text("Details")],
                            name: Some("details".to_string()),
                            content: vec![paragraph("Deterministic.")],
                        },
                    ],
                },
                Block::Entry {
                    path: "ulid.new".to_string(),
                    item_kind: ItemKind::Constant,
                    summary: vec![text("A new ULID.")],
                    body: vec![],
                },
            ],
        }]
    );
}

#[test]
fn an_entry_s_kind_is_a_function_with_a_signature_a_namespace_when_marked_else_a_constant() {
    let blocks = body(
        r"## `double`

Doubles a number.

```frost signature
fixture.double(n)
```

## `units` {.namespace}

Units of measure.

## `full_turn`

The degrees in a full turn.
",
    );
    let kinds: Vec<(&str, ItemKind)> = blocks
        .iter()
        .map(|block| match block {
            Block::Entry {
                path, item_kind, ..
            } => (path.as_str(), *item_kind),
            other => panic!("only entries: {other:?}"),
        })
        .collect();
    assert_eq!(
        kinds,
        [
            ("double", ItemKind::Function),
            ("units", ItemKind::Namespace),
            ("full_turn", ItemKind::Constant),
        ]
    );
    let Block::Entry { body, .. } = &blocks[1] else {
        unreachable!("checked above");
    };
    assert!(
        body.is_empty(),
        "the mark is not content of the namespace's entry: {body:?}"
    );
}

#[test]
fn a_marked_code_span_heading_is_a_type_with_member_entries() {
    let blocks = body(
        r"## `rng` {.type}

A generator.

### Drawing

#### `rng.int`

An Int.

```frost signature
rng.int()
```
",
    );
    assert_eq!(
        blocks,
        [Block::Type {
            name: "rng".to_string(),
            summary: vec![text("A generator.")],
            body: vec![Block::Section {
                title: vec![text("Drawing")],
                name: Some("drawing".to_string()),
                content: vec![Block::Entry {
                    path: "rng.int".to_string(),
                    item_kind: ItemKind::Function,
                    summary: vec![text("An Int.")],
                    body: vec![Block::Signature {
                        path: "rng.int".to_string(),
                        forms: vec![CallForm {
                            parameters: vec![],
                            rest: None,
                        }],
                    }],
                }],
            }],
        }]
    );
}

// -- Code --

#[test]
fn a_frost_fence_is_an_example_with_its_expectation() {
    let blocks = body(
        r"```frost
def x = 2

x * 2
#= {result: 4}
```
",
    );
    assert_eq!(
        blocks,
        [Block::Example {
            code: "def x = 2\n\nx * 2".to_string(),
            expect: Some(result(Value::Int(4))),
        }]
    );
}

#[test]
fn an_expectation_may_print_then_raise_across_lines() {
    let blocks = body(
        r"```frost
print('a')
1 / 0
#= {
#=     printed: ['a'],
#=     raises: ['division', 'zero'],
#= }
```
",
    );
    let expect = Expectation {
        outcome: Outcome::Raises(strings(&["division", "zero"])),
        printed: Some(strings(&["a"])),
    };
    assert_eq!(
        blocks,
        [Block::Example {
            code: "print('a')\n1 / 0".to_string(),
            expect: Some(expect),
        }]
    );
}

#[test]
fn a_single_raised_fragment_reads_as_a_list_of_one() {
    let blocks = body(
        r"```frost
1 / 0
#= {raises: 'zero'}
```
",
    );
    assert_eq!(
        blocks,
        [Block::Example {
            code: "1 / 0".to_string(),
            expect: Some(Expectation {
                outcome: Outcome::Raises(strings(&["zero"])),
                printed: None,
            }),
        }]
    );
}

#[test]
fn a_null_result_is_an_expectation() {
    let blocks = body(
        r"```frost
null
#= {result: null}
```
",
    );
    assert_eq!(
        blocks,
        [Block::Example {
            code: "null".to_string(),
            expect: Some(result(Value::Null)),
        }],
        "an expected Null result is distinct from no expected result"
    );
}

#[test]
fn an_expectation_may_call_print() {
    // The expectation's own `print` runs, returning Null.
    let blocks = body(
        r"```frost
null
#= {result: print('x')}
```
",
    );
    assert_eq!(
        blocks,
        [Block::Example {
            code: "null".to_string(),
            expect: Some(result(Value::Null)),
        }]
    );
}

#[test]
fn an_illustrative_fence_is_an_example_without_an_expectation() {
    let blocks = body(
        r"```frost illustrative
shape.area()
```
",
    );
    assert_eq!(
        blocks,
        [Block::Example {
            code: "shape.area()".to_string(),
            expect: None,
        }]
    );
}

#[test]
fn another_fence_is_code_in_its_language_or_none() {
    let blocks = body(
        r"```toml
radius = 1
```

```
plain
```
",
    );
    assert_eq!(
        blocks,
        [
            Block::Code {
                language: Some("toml".to_string()),
                code: "radius = 1".to_string(),
            },
            Block::Code {
                language: None,
                code: "plain".to_string(),
            },
        ]
    );
}

// -- Lists and tables --

#[test]
fn a_tight_list_item_reads_as_a_paragraph() {
    let blocks = body(
        r"- one
- two
",
    );
    assert_eq!(
        blocks,
        [Block::List {
            ordered: false,
            items: vec![vec![paragraph("one")], vec![paragraph("two")]],
        }]
    );
}

#[test]
fn a_list_item_may_hold_several_blocks_and_a_nested_list() {
    let blocks = body(
        r"1. First.

   More of the first.
2. Second.
   - Nested.
",
    );
    assert_eq!(
        blocks,
        [Block::List {
            ordered: true,
            items: vec![
                vec![paragraph("First."), paragraph("More of the first.")],
                vec![
                    paragraph("Second."),
                    Block::List {
                        ordered: false,
                        items: vec![vec![paragraph("Nested.")]],
                    },
                ],
            ],
        }]
    );
}

#[test]
fn a_changed_bullet_begins_another_list() {
    let blocks = body(
        r"- one
* two
",
    );
    assert_eq!(
        blocks,
        [
            Block::List {
                ordered: false,
                items: vec![vec![paragraph("one")]],
            },
            Block::List {
                ordered: false,
                items: vec![vec![paragraph("two")]],
            },
        ],
        "two lists stay two lists, so writing them back must keep them apart"
    );
}

#[test]
fn a_table_has_its_alignments_header_and_rows() {
    let blocks = body(
        r"| A | B | C | D |
| --- | :-- | :-: | --: |
| `x \| y` | *e* |  | d |
",
    );
    assert_eq!(
        blocks,
        [Block::Table {
            alignments: vec![
                Alignment::None,
                Alignment::Left,
                Alignment::Center,
                Alignment::Right,
            ],
            header: vec![
                vec![text("A")],
                vec![text("B")],
                vec![text("C")],
                vec![text("D")],
            ],
            rows: vec![vec![
                vec![code("x | y")],
                vec![Inline::Emphasis {
                    text: vec![text("e")]
                }],
                vec![],
                vec![text("d")],
            ]],
        }]
    );
}

// -- Inline content --

#[test]
fn a_soft_line_break_joins_text_with_a_space() {
    let blocks = body(
        r"one
two
",
    );
    assert_eq!(blocks, [paragraph("one two")]);
}

#[test]
fn escapes_read_as_the_characters_they_escape() {
    let blocks = body(r"2 \* 3 \[x\] \&amp;");
    assert_eq!(blocks, [paragraph("2 * 3 [x] &amp;")]);
}

#[test]
fn emphasis_and_strong_nest() {
    let blocks = body("**strong *both***\n");
    assert_eq!(
        blocks,
        [Block::Paragraph {
            text: vec![Inline::Strong {
                text: vec![
                    text("strong "),
                    Inline::Emphasis {
                        text: vec![text("both")]
                    },
                ],
            }],
        }]
    );
}

#[test]
fn links_point_to_urls_or_frost_paths() {
    let blocks = body(
        "[a](https://example.com) [b](frost:ext.fixture) [`map`] [c](frost:ext.fixture#links) <https://example.com/auto>\n\n## Links\n",
    );
    let link = |target: Link, text: Vec<Inline>| Inline::Link { target, text };
    let url = |url: &str| Link::Url {
        url: url.to_string(),
    };
    let frost = |path: &str, target: Target| Link::Frost {
        path: path.to_string(),
        disambiguator: None,
        target: Some(target),
    };
    let module = Target::Document {
        document: extension("fixture"),
    };
    let map = Target::Entry {
        document: DocumentId::Globals,
        path: "map".to_string(),
    };
    let section = Link::Section {
        path: "ext.fixture".to_string(),
        section: "links".to_string(),
        target: Some(Target::Section {
            document: extension("fixture"),
            name: "links".to_string(),
        }),
    };
    assert_eq!(
        blocks[..1],
        [Block::Paragraph {
            text: vec![
                link(url("https://example.com"), vec![text("a")]),
                text(" "),
                link(frost("ext.fixture", module), vec![text("b")]),
                text(" "),
                link(frost("map", map), vec![code("map")]),
                text(" "),
                link(section, vec![text("c")]),
                text(" "),
                link(
                    url("https://example.com/auto"),
                    vec![text("https://example.com/auto")]
                ),
            ],
        }]
    );
}

#[test]
fn a_link_path_may_carry_a_disambiguator() {
    let blocks = body(
        r"[`type@u64`] [`item@u64`] [`global@map`] [the type](frost:type@u64) [`type@u64`](frost:type@u64)

## `u64` {.type}

A type.

## `u64`

A constant.
",
    );
    let link = |target: &Link, text: Inline| Inline::Link {
        target: target.clone(),
        text: vec![text],
    };
    let frost = |disambiguator: Disambiguator, path: &str, target: Target| Link::Frost {
        path: path.to_string(),
        disambiguator: Some(disambiguator),
        target: Some(target),
    };
    let u64_type = frost(
        Disambiguator::Type,
        "u64",
        Target::Type {
            document: extension("fixture"),
            name: "u64".to_string(),
        },
    );
    let u64_item = frost(
        Disambiguator::Item,
        "u64",
        Target::Entry {
            document: extension("fixture"),
            path: "u64".to_string(),
        },
    );
    let map = frost(
        Disambiguator::Global,
        "map",
        Target::Entry {
            document: DocumentId::Globals,
            path: "map".to_string(),
        },
    );
    assert_eq!(
        blocks[..1],
        [Block::Paragraph {
            text: vec![
                // A shortcut shows its bare path.
                link(&u64_type, code("u64")),
                text(" "),
                link(&u64_item, code("u64")),
                text(" "),
                link(&map, code("map")),
                text(" "),
                // Any other link keeps the text it was given.
                link(&u64_type, text("the type")),
                text(" "),
                link(&u64_type, code("type@u64")),
            ],
        }]
    );
}

#[test]
fn an_unresolved_plain_shortcut_stays_text() {
    let blocks = body("[plain] and [`code` too]\n");
    assert_eq!(
        blocks,
        [Block::Paragraph {
            text: vec![text("[plain] and ["), code("code"), text(" too]")],
        }],
        "only a shortcut that is a lone code span is a Frost link"
    );
}
