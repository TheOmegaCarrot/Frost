//! Script-author documentation carried by modules: `MarkdownSource`, `markdown_source!`, its
//! attachment to extensions and host components, `Importer::modules`, and the
//! core's own documentation.
//!
//! The suite runs with the `docs` feature off (`cargo test -p frostlang`) and on
//! (`--features docs`); expectations that differ branch on the feature.

use std::sync::Arc;

use frostlang::{
    Extension, FrostError, HostComponent, ImportCtx, ImportResolver, ImporterBuilder,
    MarkdownSource, RegisteredModule, Stdlib, Value, docs, is_identifier_like_and_not_keyword,
    markdown_source, stdlib,
};

use frostlang::docs::MarkdownOrigin;

use crate::script::Script;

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

// -- Attachment --

/// Documentation of a namespace of `geometry`, on a page of its own.
fn units_docs() -> MarkdownSource {
    MarkdownSource::new("geometry.units", "made at runtime", "# Units\n")
}

#[test]
fn an_extension_has_no_docs_until_given_them() {
    let extension = Extension::new("geometry", Value::Int(1)).expect("a valid name");
    assert!(extension.docs().is_empty());
    let built = Extension::builder("geometry").build();
    assert!(built.docs().is_empty());
}

#[test]
fn an_extension_keeps_the_docs_it_is_given_in_order() {
    let extension = Extension::builder("geometry")
        .value("full_turn", Value::Int(360))
        .build()
        .with_docs([geometry_docs(), units_docs()]);
    assert_eq!(extension.docs(), [geometry_docs(), units_docs()]);
}

#[test]
fn an_extension_given_docs_again_keeps_only_the_last() {
    let extension = Extension::builder("geometry")
        .build()
        .with_docs([geometry_docs(), units_docs()])
        .with_docs([other_docs()]);
    assert_eq!(extension.docs(), [other_docs()]);
}

#[test]
fn a_renamed_extension_keeps_its_docs_and_their_name() {
    let extension = Extension::builder("geometry")
        .build()
        .with_docs([geometry_docs()])
        .rename("shapes")
        .expect("a valid name");
    assert_eq!(extension.name(), "shapes");
    let names: Vec<&str> = extension.docs().iter().map(MarkdownSource::name).collect();
    assert_eq!(
        names,
        ["geometry"],
        "documentation keeps the name the module is documented under"
    );
}

#[test]
fn a_host_component_has_no_docs_until_given_them() {
    let component = HostComponent::new("app", Value::Int(1)).expect("a valid name");
    assert!(component.docs().is_empty());
    let built = HostComponent::builder("app").build();
    assert!(built.docs().is_empty());
}

#[test]
fn a_host_component_keeps_the_docs_it_is_given_in_order() {
    let component = HostComponent::builder("app")
        .build()
        .with_docs([geometry_docs(), units_docs()]);
    assert_eq!(component.docs(), [geometry_docs(), units_docs()]);
}

#[test]
fn a_host_component_given_docs_again_keeps_only_the_last() {
    let component = HostComponent::builder("app")
        .build()
        .with_docs([geometry_docs()])
        .with_docs([other_docs()]);
    assert_eq!(component.docs(), [other_docs()]);
}

#[test]
fn a_renamed_host_component_keeps_its_docs() {
    let component = HostComponent::builder("app")
        .build()
        .with_docs([other_docs()])
        .rename("game")
        .expect("a valid name");
    assert_eq!(component.docs(), [other_docs()]);
}

// -- Importer::modules --

#[test]
fn an_empty_importer_lists_no_modules() {
    let importer = ImporterBuilder::new().build();
    assert!(importer.modules().is_empty());
}

#[test]
fn every_kind_of_module_is_listed_by_path_in_path_order() {
    let importer = ImporterBuilder::new()
        .with_component(HostComponent::new("app", Value::Int(3)).expect("a valid name"))
        .expect("an unclaimed name")
        .with_extension(Extension::new("uuid", Value::Int(2)).expect("a valid name"))
        .expect("an unclaimed name")
        .with_stdlib(
            Stdlib::new()
                .with_module(stdlib::time())
                .and_then(|stdlib| stdlib.with_module(stdlib::math()))
                .expect("distinct modules"),
        )
        .with_extension(Extension::new("datetime", Value::Int(1)).expect("a valid name"))
        .expect("an unclaimed name")
        .build();
    let paths: Vec<&str> = importer
        .modules()
        .iter()
        .map(RegisteredModule::path)
        .collect();
    assert_eq!(
        paths,
        ["app", "ext.datetime", "ext.uuid", "std.math", "std.time"]
    );
}

#[test]
fn a_listed_module_holds_what_a_script_imports() {
    let content = Value::from(vec![Value::Int(1), Value::Int(2)]);
    let importer = ImporterBuilder::new()
        .with_extension(Extension::new("pair", content.clone()).expect("a valid name"))
        .expect("an unclaimed name")
        .with_stdlib(
            Stdlib::new()
                .with_module(stdlib::math())
                .expect("one module"),
        )
        .build();
    let imported = Script::new("import('ext.pair')")
        .importer(Arc::clone(&importer))
        .run();
    let [pair, math] = importer.modules() else {
        panic!("two modules are registered, listed in path order");
    };
    assert_eq!(pair.content(), &content);
    assert_eq!(pair.content(), &imported);
    assert_eq!(
        math.content(),
        &Script::new("import('std.math')")
            .importer(Arc::clone(&importer))
            .run(),
        "a standard library module is listed with the content scripts import"
    );
}

#[test]
fn a_listed_module_carries_its_docs() {
    let importer = ImporterBuilder::new()
        .with_extension(
            Extension::builder("geometry")
                .build()
                .with_docs([geometry_docs(), units_docs()]),
        )
        .expect("an unclaimed name")
        .with_component(
            HostComponent::builder("app")
                .build()
                .with_docs([other_docs()]),
        )
        .expect("an unclaimed name")
        .with_extension(Extension::builder("bare").build())
        .expect("an unclaimed name")
        .build();
    let docs: Vec<(&str, &[MarkdownSource])> = importer
        .modules()
        .iter()
        .map(|m| (m.path(), m.docs()))
        .collect();
    assert_eq!(
        docs,
        [
            ("app", &[other_docs()][..]),
            ("ext.bare", &[]),
            ("ext.geometry", &[geometry_docs(), units_docs()]),
        ]
    );
}

#[test]
fn a_renamed_extension_is_listed_under_its_new_path() {
    let importer = ImporterBuilder::new()
        .with_extension(
            Extension::builder("geometry")
                .build()
                .with_docs([geometry_docs()])
                .rename("shapes")
                .expect("a valid name"),
        )
        .expect("an unclaimed name")
        .build();
    let [shapes] = importer.modules() else {
        panic!("one module is registered");
    };
    assert_eq!(shapes.path(), "ext.shapes");
    assert_eq!(shapes.docs(), [geometry_docs()]);
}

#[test]
fn a_replaced_standard_library_is_no_longer_listed() {
    let importer = ImporterBuilder::new()
        .with_stdlib(
            Stdlib::new()
                .with_module(stdlib::math())
                .expect("one module"),
        )
        .with_stdlib(
            Stdlib::new()
                .with_module(stdlib::time())
                .expect("one module"),
        )
        .build();
    let paths: Vec<&str> = importer
        .modules()
        .iter()
        .map(RegisteredModule::path)
        .collect();
    assert_eq!(
        paths,
        ["std.time"],
        "installing a standard library replaces the one before, in the listing too"
    );
}

#[test]
fn a_rejected_extension_is_not_listed() {
    let builder = ImporterBuilder::new()
        .with_extension(
            Extension::builder("geometry")
                .build()
                .with_docs([geometry_docs()]),
        )
        .expect("an unclaimed name");
    let rejected = Extension::builder("geometry")
        .build()
        .with_docs([other_docs()]);
    let (builder, _) = builder
        .with_extension(rejected)
        .expect_err("the name is claimed")
        .into_parts();
    let importer = builder.build();
    let [geometry] = importer.modules() else {
        panic!("only the first extension is registered");
    };
    assert_eq!(geometry.docs(), [geometry_docs()]);
}

#[test]
fn a_rejected_host_component_is_not_listed() {
    let (builder, _) = ImporterBuilder::new()
        .with_component(HostComponent::builder("std").build())
        .expect_err("`std` is reserved")
        .into_parts();
    let builder = builder
        .with_component(HostComponent::new("app", Value::Int(1)).expect("a valid name"))
        .expect("an unclaimed name");
    let (builder, _) = builder
        .with_component(HostComponent::new("app", Value::Int(2)).expect("a valid name"))
        .expect_err("the name is claimed")
        .into_parts();
    let importer = builder.build();
    let [app] = importer.modules() else {
        panic!("only the first component is registered");
    };
    assert_eq!(app.content(), &Value::Int(1));
}

/// Serves every specification it is asked for, as a resolver of dynamic
/// modules might.
#[derive(Debug)]
struct ServesAnything;

impl ImportResolver for ServesAnything {
    fn resolve(&self, _: &ImportCtx, _: &str) -> Result<Option<Value>, FrostError> {
        Ok(Some(Value::Int(0)))
    }
}

#[test]
fn modules_a_resolver_serves_are_not_listed() {
    let importer = ImporterBuilder::new()
        .append_resolver(Arc::new(ServesAnything))
        .build();
    let served = Script::new("import('anything.at.all')")
        .importer(Arc::clone(&importer))
        .run();
    assert_eq!(served, Value::Int(0), "the resolver serves the import");
    assert!(importer.modules().is_empty());
}

// -- The core's own documentation --

#[test]
fn the_globals_are_documented() {
    let globals = docs::globals();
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
    assert_uniquely_named_pages("introduction", docs::introduction());
}

#[test]
fn the_language_reference_is_in_uniquely_named_pages() {
    assert_uniquely_named_pages("reference", docs::language());
}
