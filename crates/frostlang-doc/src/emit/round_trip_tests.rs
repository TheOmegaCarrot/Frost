//! Reading Markdown and writing it back: the IR survives the round trip, and the written Markdown is canonical.
//!
//! For each input: md1 reads as IR1, which writes as md2; md2 reads as IR2, which must equal IR1;
//! and md2 read and written again must be md2 byte for byte.
//! Each fixture's canonical form is checked in beside it, pinning the spelling a whole document is written in.
//!
//! White-box: every page of a book is written by this writer, its escaping included, but nothing public reads a page back.

use frostlang::MarkdownSource;

use crate::Document;

const MODULE: &str = include_str!("fixtures/module.md");
const MODULE_CANONICAL: &str = include_str!("fixtures/module.canonical.md");
const PAGE: &str = include_str!("fixtures/page.md");
const PAGE_CANONICAL: &str = include_str!("fixtures/page.canonical.md");

fn docs(markdown: impl Into<String>) -> MarkdownSource {
    MarkdownSource::new("fixture", "a test fixture", markdown.into())
}

fn read_module(markdown: impl Into<String>) -> Document {
    Document::read_module(&docs(markdown))
        .unwrap_or_else(|error| panic!("the module reads: {error}"))
}

fn read_page(markdown: impl Into<String>) -> Document {
    Document::read_page(&docs(markdown)).unwrap_or_else(|error| panic!("the page reads: {error}"))
}

/// Checks the round trip of a module read from `markdown`, naming `case` in failures.
fn check_module_round_trip(case: &str, markdown: &str) {
    let first = read_module(markdown);
    let written = first.to_markdown();
    let second = Document::read_module(&docs(written.clone())).unwrap_or_else(|error| {
        panic!("case `{case}`: the written Markdown reads: {error}\n{written}")
    });
    assert_eq!(
        first, second,
        "case `{case}`: the module written as\n{written}\nreads back differently"
    );
    assert_eq!(
        second.to_markdown(),
        written,
        "case `{case}`: writing the canonical Markdown again changes it"
    );
}

#[test]
fn a_module_survives_the_round_trip() {
    check_module_round_trip("module fixture", MODULE);
}

#[test]
fn a_module_is_written_in_its_canonical_form() {
    assert_eq!(
        read_module(MODULE).to_markdown(),
        MODULE_CANONICAL,
        "the module fixture is written as its checked-in canonical form"
    );
    assert_eq!(
        read_module(MODULE_CANONICAL).to_markdown(),
        MODULE_CANONICAL,
        "the canonical form is written as itself"
    );
}

#[test]
fn a_page_survives_the_round_trip() {
    let first = read_page(PAGE);
    let written = first.to_markdown();
    let second = read_page(written.clone());
    assert_eq!(
        first, second,
        "the page written as\n{written}\nreads back differently"
    );
}

#[test]
fn a_page_is_written_in_its_canonical_form() {
    assert_eq!(
        read_page(PAGE).to_markdown(),
        PAGE_CANONICAL,
        "the page fixture is written as its checked-in canonical form"
    );
    assert_eq!(
        read_page(PAGE_CANONICAL).to_markdown(),
        PAGE_CANONICAL,
        "the canonical form is written as itself"
    );
}

/// Inputs whose constructs interact when written, each a module body after a title and summary.
#[test]
fn interacting_constructs_survive_the_round_trip() {
    // Each body as written, less the newline ending its last line.
    let cases = [
        (
            "three adjacent bullet lists",
            r"- a

* b

+ c",
        ),
        (
            "three adjacent numbered lists",
            r"1. a

1) b

1. c",
        ),
        ("emphasis in strong emphasis", r"**_bold italic_**"),
        ("strong emphasis in emphasis", r"*__italic bold__*"),
        ("emphasis in emphasis", r"*_x_*"),
        ("adjacent emphasis", r"_a_*b*"),
        ("adjacent strong emphasis", r"__a__**b**"),
        (
            "emphasis ending in punctuation before a letter",
            r"*a.*&#98;",
        ),
        (
            "emphasis starting with punctuation after a letter",
            r"&#120;*.y*",
        ),
        (
            "shortcut before a parenthesis",
            r"[`seed`](frost:seed)(42) calls it.",
        ),
        (
            "shortcut before a colon",
            r"- [`seed`](frost:seed): resets.",
        ),
        (
            "shortcut before a bracket",
            r"[`seed`](frost:seed)[x] after",
        ),
        (
            "shortcut before a link",
            r"[`a`](frost:a)[b](https://example.com)",
        ),
        ("Frost path with parentheses", r"[x](frost:f(x))"),
        (
            "disambiguated shortcuts",
            r"[`type@u64`], [`item@u64`], and [`global@map`]",
        ),
        (
            "disambiguated link with text",
            r"[the type](frost:type@u64)",
        ),
        (
            "disambiguated link showing its prefix",
            r"[`type@u64`](frost:type@u64)",
        ),
        (
            "links to a section",
            r"[the rule](frost:lang.functions#rest-parameters) and [`lang.functions`](frost:lang.functions#rest-parameters)",
        ),
        ("Frost path with a space", r"[x](<frost:a b>)"),
        ("destination with a backslash", r"[x](a\\*b)"),
        ("destination with an entity", r"[x](&amp;amp;)"),
        (
            "destination with a pipe in a cell",
            r"| a |
| - |
| [x](a\|b) |",
        ),
        ("newline from a reference", r"a&#10;- b"),
        ("leading space from a reference", r"&#32;leading"),
        ("trailing space from a reference", r"trailing&#32;"),
        ("tab from a reference", r"a&#9;b"),
        ("code span with backticks", r"`` `a` `` and ``` a``b ```"),
        ("escaped heading braces", r"## The empty Map \{\}"),
        (
            "escaped braces before a closing sequence",
            r"## Sets \{\} ##",
        ),
        (
            "escaped braces in a setext heading",
            r"Sets \{\}
---",
        ),
        ("a closing brace alone", r"## Sets }"),
        ("emphasis beginning with a space", r"*&#32;a*"),
        ("emphasis ending with a space", r"*a&#32;*"),
        ("emphasis beginning with a no-break space", r"*&nbsp;a*"),
        ("adjacent emphasis filling strong emphasis", r"**_a_*b***"),
        (
            "adjacent emphasis filling strong emphasis, underscored",
            r"__*a*_b___",
        ),
        ("Frost path with a backtick", r"[``a`b``](frost:a`b)"),
        ("Frost path with two spaces", r"[`a  b`](<frost:a  b>)"),
        ("destination with a newline", r"[x](<a&#10;b>)"),
    ];
    for (case, body) in cases {
        check_module_round_trip(case, &format!("# Title\n\nSummary.\n\n{body}\n"));
    }
}

/// Every small inline Markdown that reads, written from what it reads as and read back.
///
/// Emphasis is written by modelling CommonMark's delimiter rules, which hand-picked cases cannot cover.
/// Enumerating inputs, rather than IR, keeps every case one that reading actually produces.
#[test]
fn every_small_inline_input_survives_the_round_trip() {
    const TOKENS: [&str; 8] = ["a", ".", " ", "*", "_", "`c`", "&#32;", "[x](u)"];
    let mut inputs = vec![String::new()];
    for _ in 0..6 {
        inputs = inputs
            .iter()
            .flat_map(|input| TOKENS.iter().map(move |token| format!("{input}{token}")))
            .collect();
        for input in &inputs {
            let markdown = format!("# Title\n\nSummary.\n\n{input}\n");
            let Ok(first) = Document::read_module(&docs(markdown)) else {
                continue;
            };
            let written = first.to_markdown();
            let second = Document::read_module(&docs(written.clone())).unwrap_or_else(|error| {
                panic!(
                    "{input:?} reads, but is written as Markdown that does not: {error}\n{written}"
                )
            });
            assert_eq!(
                first.body, second.body,
                "{input:?} is written as\n{written}\nwhich reads back differently"
            );
        }
    }
}
