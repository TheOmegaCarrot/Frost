//! The first-party book: the documentation of the language, the standard library, and every first-party extension.

use std::collections::BTreeSet;
use std::process::Command;

use frostlang_doc::DocSet;

use crate::support::Scratch;

/// Each first-party extension's name and documentation.
fn extensions() -> [(&'static str, Vec<frostlang::MarkdownSource>); 6] {
    [
        ("argparse", frostlang_argparse::docs()),
        ("datetime", frostlang_datetime::docs()),
        ("formats", frostlang_formats::docs()),
        ("http", frostlang_http::docs()),
        ("sqlite", frostlang_sqlite::docs()),
        ("uuid", frostlang_uuid::docs()),
    ]
}

#[test]
fn every_link_across_the_first_party_documentation_resolves() {
    // Each extension's own check leaves links into modules its configurations lack to this one.
    // A complete set is made only when every link in it resolves.
    let docs: Vec<Vec<frostlang::MarkdownSource>> =
        extensions().into_iter().map(|(_, docs)| docs).collect();
    let set = match DocSet::complete(&docs) {
        Ok(set) => set,
        Err(error) => {
            panic!("the first-party documentation assembles, every link resolving: {error}")
        }
    };
    let documented: Vec<&str> = set.modules().map(|(path, _)| path).collect();
    for (name, _) in extensions() {
        let path = format!("ext.{name}");
        assert!(
            documented.contains(&path.as_str()),
            "{path} is in the set: {documented:?}"
        );
    }
}

#[test]
fn the_docs_subcommand_writes_the_first_party_book() {
    let output = tempfile::tempdir().expect("a scratch directory");
    let ran = Command::new(env!("CARGO_BIN_EXE_frost"))
        .arg("docs")
        .arg("-o")
        .arg(output.path())
        .output()
        .expect("`frost` should run");
    assert!(
        ran.status.success(),
        "`frost docs` succeeds, but failed with: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let summary = std::fs::read_to_string(output.path().join("src/SUMMARY.md"))
        .expect("the book has a summary");
    // Exactly the extensions whose links the whole-tree check covers: one `frost` installs beyond them escapes that check.
    let in_book: BTreeSet<&str> = summary
        .lines()
        .filter_map(|line| line.split_once("](ext/")?.1.strip_suffix(".md)"))
        .filter(|name| !name.contains('/'))
        .collect();
    let checked: BTreeSet<&str> = extensions().into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        in_book, checked,
        "the book documents exactly the extensions the whole-tree check covers: {summary}"
    );
}

#[test]
fn the_docs_subcommand_writes_frost_s_own_page_under_its_name() {
    let output = tempfile::tempdir().expect("a scratch directory");
    let ran = Command::new(env!("CARGO_BIN_EXE_frost"))
        .arg("docs")
        .arg("-o")
        .arg(output.path())
        .output()
        .expect("`frost` should run");
    assert!(
        ran.status.success(),
        "`frost docs` succeeds, but failed with: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let summary = std::fs::read_to_string(output.path().join("src/SUMMARY.md"))
        .expect("the book has a summary");
    let Some((_, program_part)) = summary.split_once("\n# frost\n") else {
        panic!("the program's part is headed `frost`: {summary}");
    };
    let program_part = program_part
        .split_once("\n# ")
        .map_or(program_part, |(part, _)| part);
    assert_eq!(
        program_part.trim(),
        "- [The frost command](program/frost.md)\n    - [The documentation as Frost data](program/frost/data.md)",
        "the part lists the page about `frost`, with the page under it nested: {summary}"
    );
    let page = std::fs::read_to_string(output.path().join("src/program/frost.md"))
        .expect("the page is written under `program/`");
    assert!(
        page.starts_with("# The frost command\n"),
        "the page is `frost`'s own: {page}"
    );
}

#[test]
fn the_docs_subcommand_writes_a_frost_module_that_a_script_imports() {
    let scratch = Scratch::new();
    // Beside the module, so it is found in the script's own directory.
    scratch.write(
        "tools/main.frst",
        r"
def docs = import('docs').docs
def frost_page = {kind: 'page', family: 'host', name: 'frost'}
def found = docs.documents @ filter(fn entry -> entry.document == frost_page)
print(len(found))
print(found[0].content.title)
",
    );
    let ran = scratch.run(&["docs", "--format", "frost", "-o", "tools/docs.frst"]);
    assert_eq!(
        ran.status, 0,
        "`frost docs --format frost` succeeds: {ran:?}"
    );
    assert_eq!(ran.stdout, "", "{ran:?}");
    assert_eq!(ran.stderr, "", "{ran:?}");

    // The whole first-party set imports under `frost`'s own limits.
    let ran = scratch.run(&["tools/main.frst"]);
    assert_eq!(ran.status, 0, "the script imports the module: {ran:?}");
    assert_eq!(
        ran.printed(),
        ["1", "The frost command"],
        "the module holds `frost`'s own page, `host.frost`, once: {ran:?}"
    );
}
