//! The Frost-data backend: a doc set as the source of a Frost module whose export `docs` is the set's Frost form.

use frostlang::compile::{CompilerOptions, compile_program};
use frostlang::{ImporterBuilder, Value, Vm, to_value};
use frostlang_doc::{DocSet, frost_module};

use crate::geometry;

/// A set holding the core's documentation and the geometry extension's: many documents,
/// and Strings with newlines and quotes in them, such as examples' code.
fn set() -> DocSet {
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(geometry::docs("")))
        .expect("an empty importer accepts any extension")
        .build();
    DocSet::from_importer(&importer).expect("the set assembles")
}

/// The value `source`, a module, exports as `docs`, failing unless it exports that alone.
fn exported_docs(source: &str) -> Value {
    let program = compile_program("docs.frst", source, CompilerOptions::new())
        .unwrap_or_else(|errors| panic!("the module compiles:\n{}", errors.render_narrated()));
    let closure = program
        .code
        .into_closure()
        .expect("the module captures nothing");
    let result = Vm::factory()
        .build(closure)
        .run()
        .unwrap_or_else(|error| panic!("the module runs: {}", error.into_error().message()));
    let exports: Vec<&str> = result.exports().map(|(name, _)| name).collect();
    assert_eq!(exports, ["docs"], "the module exports `docs` alone");
    result
        .get_export("docs")
        .expect("`docs` is exported")
        .clone()
}

#[test]
fn the_module_is_one_line_exporting_docs() {
    let source = frost_module::render(&set());
    assert!(
        source.starts_with("export def docs = {"),
        "the module exports the set's Frost form, a Map, as `docs`: {}",
        &source[..source.len().min(200)]
    );
    // Compact: the literal's Strings escape their newlines, so the module's only one ends it.
    assert!(
        source.ends_with("}\n") && source.matches('\n').count() == 1,
        "the module is one line, the compact literal, ending with a newline: {}",
        &source[source.len().saturating_sub(200)..]
    );
}

#[test]
fn the_exported_docs_are_the_set_s_frost_form() {
    let set = set();
    let docs = exported_docs(&frost_module::render(&set));
    let expected = to_value(&set).expect("the set serializes");
    // The values are large, so a mismatch shows only where they start to differ.
    if docs != expected {
        let (written, expected) = (docs.to_pretty_string(), expected.to_pretty_string());
        let difference = written
            .lines()
            .zip(expected.lines())
            .enumerate()
            .find(|(_, (written, expected))| written != expected);
        panic!(
            "`docs` is the set's Frost form, but their renderings differ at (line, (written, expected)): {difference:?}"
        );
    }
}
