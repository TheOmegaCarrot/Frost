//! The canonical Markdown each construct is written as, and that it reads back as what was written.
//!
//! White-box, as `round_trip_tests` is.

use frostlang::{MarkdownSource, Value};

use crate::{
    Alignment, Block, CallForm, Disambiguator, Document, Expectation, Inline, ItemKind, Link,
    Outcome,
};

/// Plain text reading `content`.
fn text(content: &str) -> Inline {
    Inline::Text {
        text: content.to_string(),
    }
}

/// A code span holding `source`.
fn code(source: &str) -> Inline {
    Inline::Code {
        code: source.to_string(),
    }
}

/// A paragraph of plain text reading `content`.
fn paragraph(content: &str) -> Block {
    Block::Paragraph {
        text: vec![text(content)],
    }
}

/// Owned copies of `texts`, as an expectation's fragments or printed lines.
fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(ToString::to_string).collect()
}

/// The Markdown written for a module whose body is `body`, checked to read back as that module.
fn write(body: Vec<Block>) -> String {
    let module = Document {
        name: "fixture".to_string(),
        title: "Title".to_string(),
        summary: vec![text("Summary.")],
        body,
    };
    let written = module.to_markdown();
    let read = Document::read_module(&MarkdownSource::new("fixture", "a test", written.clone()))
        .unwrap_or_else(|error| panic!("the written Markdown reads: {error}\n{written}"));
    assert_eq!(
        read, module,
        "the written Markdown reads back differently:\n{written}"
    );
    written
}

/// The form of a call with no arguments, as a signature's line `f()` writes it.
fn no_arguments() -> CallForm {
    CallForm {
        parameters: vec![],
        rest: None,
    }
}

#[test]
fn headings_take_their_level_from_nesting() {
    let written = write(vec![Block::Section {
        title: vec![text("Section")],
        name: Some("section".to_string()),
        content: vec![
            Block::Type {
                name: "rng".to_string(),
                summary: vec![text("A generator.")],
                body: vec![Block::Entry {
                    path: "rng.int".to_string(),
                    item_kind: ItemKind::Function,
                    summary: vec![text("An Int.")],
                    body: vec![Block::Signature {
                        path: "rng.int".to_string(),
                        forms: vec![no_arguments()],
                    }],
                }],
            },
            Block::Entry {
                path: "seed".to_string(),
                item_kind: ItemKind::Constant,
                summary: vec![text("A seed.")],
                body: vec![paragraph("More.")],
            },
        ],
    }]);
    assert_eq!(
        written,
        r"# Title

Summary.

## Section

### `rng` {.type}

A generator.

#### `rng.int`

An Int.

```frost signature
rng.int()
```

### `seed`

A seed.

More.
"
    );
}

#[test]
fn an_entry_s_kind_is_written_as_its_signature_its_mark_or_neither() {
    let entry = |path: &str, item_kind, body| Block::Entry {
        path: path.to_string(),
        item_kind,
        summary: vec![text("What it is.")],
        body,
    };
    let signature = Block::Signature {
        path: "fixture.f".to_string(),
        forms: vec![no_arguments()],
    };
    let written = write(vec![
        entry("f", ItemKind::Function, vec![signature]),
        entry("limit", ItemKind::Constant, vec![]),
        entry("units", ItemKind::Namespace, vec![paragraph("More.")]),
    ]);
    assert_eq!(
        written,
        r"# Title

Summary.

## `f`

What it is.

```frost signature
fixture.f()
```

## `limit`

What it is.

## `units` {.namespace}

What it is.

More.
"
    );
}

#[test]
fn examples_and_code_are_fenced() {
    let written = write(vec![
        Block::Example {
            code: "f(1)".to_string(),
            expect: Some(Expectation {
                outcome: Outcome::Result(Value::from(vec![Value::Int(1), Value::from("a")])),
                printed: None,
            }),
        },
        Block::Example {
            code: "h()".to_string(),
            expect: Some(Expectation {
                outcome: Outcome::Raises(strings(&["one"])),
                printed: Some(strings(&["a", "b"])),
            }),
        },
        Block::Example {
            code: "k()".to_string(),
            expect: Some(Expectation {
                outcome: Outcome::Raises(strings(&["one", "two"])),
                printed: None,
            }),
        },
        Block::Example {
            code: "g()".to_string(),
            expect: None,
        },
        Block::Code {
            language: Some("toml".to_string()),
            code: "a = 1".to_string(),
        },
        Block::Code {
            language: None,
            code: "```\nfenced inside\n```".to_string(),
        },
    ]);
    assert_eq!(
        written,
        r#"# Title

Summary.

```frost
f(1)
#= {result: [ 1, "a" ]}
```

```frost
h()
#= {raises: "one", printed: [ "a", "b" ]}
```

```frost
k()
#= {raises: [ "one", "two" ]}
```

```frost illustrative
g()
```

```toml
a = 1
```

````
```
fenced inside
```
````
"#
    );
}

#[test]
fn lists_and_tables_have_one_spelling() {
    let item = |content: &str| vec![paragraph(content)];
    let written = write(vec![
        Block::List {
            ordered: false,
            items: vec![item("a"), vec![paragraph("b"), paragraph("b, again")]],
        },
        Block::List {
            ordered: false,
            items: vec![item("c")],
        },
        Block::List {
            ordered: true,
            items: vec![
                item("one"),
                vec![
                    paragraph("two"),
                    Block::List {
                        ordered: false,
                        items: vec![item("nested")],
                    },
                ],
            ],
        },
        Block::Table {
            alignments: vec![Alignment::None, Alignment::Right],
            header: vec![vec![text("A")], vec![text("B")]],
            rows: vec![vec![vec![code("x | y")], vec![]]],
        },
    ]);
    assert_eq!(
        written,
        r"# Title

Summary.

- a
- b

  b, again

* c

1. one
2. two

   - nested

| A | B |
| --- | --: |
| `x \| y` |  |
"
    );
}

#[test]
fn inline_content_escapes_what_markdown_would_read_as_syntax() {
    let written = write(vec![
        Block::Paragraph {
            text: vec![
                text("1. 2 * 3 [x] &amp; #"),
                code("a`b"),
                Inline::Emphasis {
                    text: vec![text("em")],
                },
                Inline::Strong {
                    text: vec![text("strong")],
                },
            ],
        },
        paragraph("- not a list"),
    ]);
    assert_eq!(
        written,
        r"# Title

Summary.

1\. 2 \* 3 \[x\] \&amp; \#``a`b``*em*__strong__

\- not a list
"
    );
}

#[test]
fn a_link_is_inline_but_for_a_shortcut_showing_its_path() {
    let frost = |path: &str, disambiguator| Link::Frost {
        path: path.to_string(),
        disambiguator,
        target: None,
    };
    let section = || Link::Section {
        path: "lang.functions".to_string(),
        section: "rest-parameters".to_string(),
        target: None,
    };
    let url = Link::Url {
        url: "https://example.com/a b".to_string(),
    };
    let links = [
        (frost("seed", None), code("seed")),
        (frost("seed", None), text("seeding")),
        (frost("u64", Some(Disambiguator::Type)), code("u64")),
        // No shortcut names a section, so one is inline even where its text is its path's code.
        (section(), text("the rule")),
        (section(), code("lang.functions")),
        (url, text("spaced")),
    ];
    let body = links
        .into_iter()
        .map(|(target, text)| Block::Paragraph {
            text: vec![Inline::Link {
                target,
                text: vec![text],
            }],
        })
        .collect();
    assert_eq!(
        write(body),
        r"# Title

Summary.

[`seed`]

[seeding](frost:seed)

[`type@u64`]

[the rule](frost:lang.functions#rest-parameters)

[`lang.functions`](frost:lang.functions#rest-parameters)

[spaced](<https://example.com/a b>)
"
    );
}
