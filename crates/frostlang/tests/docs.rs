//! Script-author documentation: `MarkdownSource`, `markdown_source!`, `ModuleMarkdown`, and `DocSetInput`
//! with the core's own documents it holds.
//!
//! The suite runs with the `docs` feature off (`cargo test -p frostlang`) and on
//! (`--features docs`); expectations that differ branch on the feature.

use frostlang::stdlib::StdlibConfig;
use frostlang::{
    DocSetInput, MarkdownSource, ModuleMarkdown, Stdlib, is_identifier_like_and_not_keyword,
    markdown_source, stdlib,
};

use frostlang::docs::MarkdownOrigin;

/// The Markdown of `tests/docs/geometry.md`, read directly.
const GEOMETRY_MARKDOWN: &str = include_str!("docs/geometry.md");

/// Whether `markdown_source!` keeps Markdown in this build.
const DOCS_ENABLED: bool = cfg!(feature = "docs");

/// What `markdown_source!` holds of `markdown` in this build.
fn kept(markdown: &'static str) -> Option<&'static str> {
    DOCS_ENABLED.then_some(markdown)
}

fn geometry_docs() -> MarkdownSource {
    markdown_source!("geometry", file = "docs/geometry.md")
}

fn other_docs() -> MarkdownSource {
    MarkdownSource::new("other", "made at runtime", "# Other\n")
}

// -- markdown_source! --

#[test]
fn inline_markdown_is_kept_only_with_the_feature() {
    let docs = markdown_source!(
        "geometry",
        r"# Geometry

Shapes and their measures.
"
    );
    assert_eq!(docs.name(), "geometry");
    assert_eq!(
        docs.markdown(),
        kept("# Geometry\n\nShapes and their measures.\n"),
        "inline Markdown is kept exactly when the `docs` feature is on"
    );
}

#[test]
fn inline_markdown_names_its_invocation_as_its_origin() {
    // Where `markdown_source!` begins on the next line.
    let (line, column) = (line!() + 1, 16);
    let docs = markdown_source!("geometry", "# Geometry\n");
    assert_eq!(
        docs.origin(),
        &MarkdownOrigin::Inline {
            package: "frostlang",
            file: file!(),
            line,
            column,
        },
        "inline Markdown comes from where the macro is invoked"
    );
    assert_eq!(
        docs.origin().to_string(),
        format!("{}:{line}:{column}", file!())
    );
}

#[test]
fn a_file_is_read_relative_to_the_invoking_file_only_with_the_feature() {
    assert_eq!(
        geometry_docs().markdown(),
        kept(GEOMETRY_MARKDOWN),
        "the file beside this test is read exactly when the `docs` feature is on"
    );
}

#[cfg(not(feature = "docs"))]
#[test]
fn without_the_feature_a_file_is_never_read() {
    // This compiles only because the missing file is never read.
    let docs = markdown_source!("missing", file = "docs/no-such-file.md");
    assert_eq!(docs.markdown(), None);
}

#[test]
fn a_file_origin_names_the_file_and_its_includer() {
    let docs = geometry_docs();
    assert_eq!(
        docs.origin(),
        &MarkdownOrigin::File {
            package: "frostlang",
            path: "docs/geometry.md",
            included_by: file!(),
        },
    );
    assert_eq!(
        docs.origin().to_string(),
        format!("docs/geometry.md (included by {})", file!()),
    );
}

#[test]
fn a_trailing_comma_is_accepted() {
    let inline = markdown_source!("geometry", "# Geometry\n",);
    let file = markdown_source!("geometry", file = "docs/geometry.md",);
    assert_eq!(inline.name(), "geometry");
    assert_eq!(file, geometry_docs());
}

#[test]
fn the_macro_initializes_consts_and_statics() {
    const INLINE: MarkdownSource = markdown_source!("inline", "# Inline\n");
    static FILE: MarkdownSource = markdown_source!("geometry", file = "docs/geometry.md");
    assert_eq!(INLINE.name(), "inline");
    assert_eq!(INLINE.markdown(), kept("# Inline\n"));
    assert_eq!(FILE, geometry_docs());
}

// -- MarkdownSource::new --

#[test]
fn runtime_docs_keep_their_markdown_whatever_the_feature() {
    let markdown = String::from("# Made\n\nAt runtime.\n");
    let docs = MarkdownSource::new(String::from("made"), "a host", markdown.clone());
    assert_eq!(docs.name(), "made");
    assert_eq!(docs.origin(), &MarkdownOrigin::Label("a host".into()));
    assert_eq!(docs.origin().to_string(), "a host");
    assert_eq!(
        docs.markdown(),
        Some(markdown.as_str()),
        "a host's own Markdown is its choice, not the feature's"
    );
}

// -- ModuleMarkdown --

/// Documentation of a namespace of `geometry`, in a document of its own.
fn units_docs() -> MarkdownSource {
    MarkdownSource::new("geometry.units", "made at runtime", "# Units\n")
}

/// Documentation of another namespace of `geometry`, in a document of its own.
fn angles_docs() -> MarkdownSource {
    MarkdownSource::new("geometry.angles", "made at runtime", "# Angles\n")
}

#[test]
fn a_module_s_documentation_is_its_own_document_alone_until_namespaces_are_added() {
    let docs = ModuleMarkdown::new(geometry_docs());
    assert_eq!(
        docs.name(),
        "geometry",
        "the module is named by its own document"
    );
    assert_eq!(docs.own(), &geometry_docs());
    assert!(docs.namespaces().is_empty(), "{docs:?}");
}

#[test]
fn a_module_s_namespace_documents_are_kept_in_the_order_added() {
    let docs = ModuleMarkdown::new(geometry_docs())
        .with_namespace(units_docs())
        .with_namespace(angles_docs());
    assert_eq!(docs.name(), "geometry");
    assert_eq!(docs.own(), &geometry_docs(), "the own document stays first");
    assert_eq!(docs.namespaces(), [units_docs(), angles_docs()]);
}

// -- DocSetInput --

/// Each module `input` holds, by path, with its documentation's name.
fn mounted(input: &DocSetInput) -> Vec<(&str, &str)> {
    input
        .modules()
        .map(|(path, docs)| (path, docs.name()))
        .collect()
}

#[test]
fn a_new_input_holds_the_core_s_documents_alone() {
    for (what, input) in [
        ("new", DocSetInput::new()),
        ("default", DocSetInput::default()),
    ] {
        assert_eq!(mounted(&input), [], "a {what} input holds no module");
        assert!(
            input.host_pages().is_empty(),
            "a {what} input holds no host page"
        );
        assert_eq!(input.globals().name(), "globals");
        assert!(
            !input.introduction().is_empty() && !input.language().is_empty(),
            "a {what} input holds the introduction and the language reference"
        );
    }
}

#[test]
fn each_module_mounts_where_the_method_adding_it_says_in_the_order_added() {
    let stdlib = Stdlib::new()
        .with_module(stdlib::time())
        .and_then(|stdlib| stdlib.with_module(stdlib::math()))
        .expect("distinct modules");
    let app = ModuleMarkdown::new(other_docs());
    let input = DocSetInput::new()
        .with_extension(ModuleMarkdown::new(geometry_docs()).with_namespace(units_docs()))
        .with_component(app.clone())
        .with_stdlib(&stdlib);
    assert_eq!(
        mounted(&input),
        [
            ("ext.geometry", "geometry"),
            ("other", "other"),
            ("std.time", "time"),
            ("std.math", "math"),
        ],
        "an extension under `ext`, a component at the root, a standard library module under `std`"
    );
    let (_, component) = input
        .modules()
        .find(|(path, _)| *path == "other")
        .expect("the component is held");
    assert_eq!(component, &app, "a module's documentation is held as given");
}

#[test]
fn the_standard_library_adds_the_documentation_of_every_module_it_holds() {
    let stdlib = Stdlib::complete(StdlibConfig::default());
    let input = DocSetInput::new().with_stdlib(&stdlib);
    let expected: Vec<(String, String)> = stdlib
        .modules()
        .iter()
        .map(|module| (format!("std.{}", module.name()), module.name().to_string()))
        .collect();
    let held: Vec<(String, String)> = input
        .modules()
        .map(|(path, docs)| (path.to_string(), docs.name().to_string()))
        .collect();
    assert_eq!(
        held, expected,
        "every module ships documentation named for it"
    );
    for (path, docs) in input.modules() {
        assert_eq!(
            docs.own().markdown().is_some(),
            DOCS_ENABLED,
            "the documentation of `{path}` is compiled in exactly when the `docs` feature is on"
        );
    }
}

#[test]
fn every_method_adds_and_none_replaces() {
    let stdlib = Stdlib::new()
        .with_module(stdlib::math())
        .expect("one module");
    let input = DocSetInput::new()
        .with_stdlib(&stdlib)
        .with_stdlib(&stdlib)
        .with_extension(ModuleMarkdown::new(geometry_docs()))
        .with_extension(ModuleMarkdown::new(geometry_docs()))
        .with_host_pages([other_docs()])
        .with_host_pages([geometry_docs()]);
    assert_eq!(
        mounted(&input),
        [
            ("std.math", "math"),
            ("std.math", "math"),
            ("ext.geometry", "geometry"),
            ("ext.geometry", "geometry"),
        ],
        "a module given twice is held twice, for building the set to report"
    );
    assert_eq!(
        input.host_pages(),
        [other_docs(), geometry_docs()],
        "host pages added later follow those added before"
    );
}

// -- The core's own documentation --

#[test]
fn the_globals_are_documented() {
    let input = DocSetInput::new();
    let globals = input.globals();
    assert_eq!(globals.name(), "globals");
    assert_eq!(
        globals.markdown().is_some(),
        DOCS_ENABLED,
        "the globals' Markdown is compiled in exactly when the `docs` feature is on"
    );
}

/// Checks that `pages`, the pages of `what`, are compiled in exactly with the feature, and are uniquely named by paths.
fn assert_uniquely_named_pages(what: &str, pages: &[MarkdownSource]) {
    assert!(!pages.is_empty(), "the {what} has at least one page");
    for page in pages {
        assert_eq!(
            page.markdown().is_some(),
            DOCS_ENABLED,
            "{what} page `{}` is compiled in exactly when the `docs` feature is on",
            page.name()
        );
    }
    let mut names: Vec<&str> = pages.iter().map(MarkdownSource::name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(
        names.len(),
        pages.len(),
        "the {what}'s page names are unique"
    );
    // A page's name is a path: names without a `.`, joined by them.
    // A page under another comes after it, and before any page outside it, so that a table of contents can nest pages as listed.
    for (index, page) in pages.iter().enumerate() {
        let name = page.name();
        assert!(
            name.split('.').all(is_identifier_like_and_not_keyword),
            "{what} page `{name}` is named by a path of names"
        );
        if let Some((parent, _)) = name.rsplit_once('.') {
            let parent_index = pages[..index]
                .iter()
                .position(|earlier| earlier.name() == parent);
            let Some(parent_index) = parent_index else {
                panic!("{what} page `{name}` comes after its parent page, `{parent}`");
            };
            let under_parent = format!("{parent}.");
            assert!(
                pages[parent_index + 1..index]
                    .iter()
                    .all(|between| between.name().starts_with(&under_parent)),
                "{what} page `{name}` is not separated from its parent page, `{parent}`, by a page outside it"
            );
        }
    }
}

#[test]
fn the_language_is_introduced_in_uniquely_named_pages() {
    assert_uniquely_named_pages("introduction", DocSetInput::new().introduction());
}

#[test]
fn the_language_reference_is_in_uniquely_named_pages() {
    assert_uniquely_named_pages("reference", DocSetInput::new().language());
}
