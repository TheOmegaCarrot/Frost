//! The canonical Markdown each construct is written as, and that it reads back as what was written.

use frostlang::{MarkdownSource, Value};
use frostlang_doc::{Alignment, Block, Document, Expectation, Inline, LinkTarget, Outcome};

use crate::helpers::{code, paragraph, strings, text};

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
                    summary: vec![text("An Int.")],
                    body: vec![],
                }],
            },
            Block::Entry {
                path: "seed".to_string(),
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

### `seed`

A seed.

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
    let link = |target: LinkTarget, text: Vec<Inline>| Inline::Link { target, text };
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
        Block::Paragraph {
            text: vec![
                link(
                    LinkTarget::Frost {
                        path: "seed".to_string(),
                        disambiguator: None,
                    },
                    vec![code("seed")],
                ),
                text(" "),
                link(
                    LinkTarget::Frost {
                        path: "seed".to_string(),
                        disambiguator: None,
                    },
                    vec![text("seeding")],
                ),
                text(" "),
                link(
                    LinkTarget::Url {
                        url: "https://example.com/a b".to_string(),
                    },
                    vec![text("spaced")],
                ),
            ],
        },
        paragraph("- not a list"),
    ]);
    assert_eq!(
        written,
        r"# Title

Summary.

1\. 2 \* 3 \[x\] \&amp; \#``a`b``*em*__strong__

[`seed`] [seeding](frost:seed) [spaced](<https://example.com/a b>)

\- not a list
"
    );
}
