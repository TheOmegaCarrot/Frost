//! `Importer::modules`: the modules of an importer's registry, each with its path and content.

use std::sync::Arc;

use frostlang::{
    Extension, FrostError, HostComponent, ImportCtx, ImportResolver, ImporterBuilder,
    RegisteredModule, Stdlib, Value, stdlib,
};

use crate::script::Script;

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
fn a_renamed_extension_is_listed_under_its_new_path() {
    let importer = ImporterBuilder::new()
        .with_extension(
            Extension::new("geometry", Value::Int(1))
                .and_then(|extension| extension.rename("shapes"))
                .expect("valid names"),
        )
        .expect("an unclaimed name")
        .build();
    let [shapes] = importer.modules() else {
        panic!("one module is registered");
    };
    assert_eq!(shapes.path(), "ext.shapes");
    assert_eq!(shapes.content(), &Value::Int(1));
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
        .with_extension(Extension::new("geometry", Value::Int(1)).expect("a valid name"))
        .expect("an unclaimed name");
    let rejected = Extension::new("geometry", Value::Int(2)).expect("a valid name");
    let (builder, _) = builder
        .with_extension(rejected)
        .expect_err("the name is claimed")
        .into_parts();
    let importer = builder.build();
    let [geometry] = importer.modules() else {
        panic!("only the first extension is registered");
    };
    assert_eq!(geometry.content(), &Value::Int(1));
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
