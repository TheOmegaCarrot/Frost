//! The extension's FrostDoc.

use frostlang_uuid::{docs, extension};

#[test]
fn the_documentation_passes_its_check() {
    if let Err(error) = frostlang_doc::check_extension(docs(), [extension()]) {
        panic!("{error}");
    }
}

#[test]
fn markdown_source_keeps_markdown_whenever_frostlang_docs_is_enabled() {
    // This crate has no `docs` feature of its own: `frostlang/docs` is enabled only through the `frostlang-doc` dev-dependency.
    // `markdown_source!` must decide by `frostlang`'s features, not by those of the crate invoking it.
    let module = docs();
    for docs in std::iter::once(module.own()).chain(module.namespaces()) {
        assert!(
            docs.markdown().is_some(),
            "{} keeps its Markdown with `frostlang/docs` enabled",
            docs.name()
        );
    }
}
