//! What each check builds a set from, which importers it checks against, and which documents it checks.

use std::sync::Arc;

use frostlang::stdlib::StdlibConfig;
use frostlang::{
    DocSetInput, Extension, Importer, ImporterBuilder, MarkdownSource, ModuleMarkdown, Stdlib,
    StdlibModule,
};
use frostlang_doc::{
    DocumentId, Location, Problem, check_extension, check_extension_with_importers, check_host,
};

use crate::geometry::{self, at, failures, problems};

/// Examples importing a standard library module that only the complete standard library holds,
/// and another extension, `ext.uuid`.
const IMPORTS: &str = r"## Imports

```frost
type(import('std.fs'))
#= {result: 'Map'}
```

```frost
type(import('ext.uuid'))
#= {result: 'Map'}
```
";

/// An importer with the complete standard library, the extension, and `ext.uuid`.
fn uuid_importer() -> Arc<Importer> {
    let uuid = Extension::builder("uuid").build();
    ImporterBuilder::new()
        .with_stdlib(Stdlib::complete(StdlibConfig::default()))
        .with_extension(geometry::extension(false))
        .and_then(|importer| importer.with_extension(uuid))
        .expect("each extension has its own name")
        .build()
}

/// An importer with the complete standard library and the extension.
fn geometry_importer() -> Arc<Importer> {
    ImporterBuilder::new()
        .with_stdlib(Stdlib::complete(StdlibConfig::default()))
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .build()
}

#[test]
fn check_extension_installs_each_configuration_alone_beside_the_complete_standard_library() {
    let failures = failures(check_extension(
        geometry::docs(IMPORTS),
        [geometry::extension(false)],
    ));
    let problems = problems(&failures);
    let [(place, Problem::FailedExample { ordinal, .. })] = problems.as_slice() else {
        panic!("only the example importing another extension fails: {failures:?}");
    };
    assert_eq!(
        (place, *ordinal),
        (&at(None), 2),
        "the second example, importing `ext.uuid`, fails; the first, importing `std.fs`, passes"
    );
}

#[test]
fn check_extension_with_importers_runs_examples_against_the_importers_given() {
    let checked = check_extension_with_importers(
        geometry::docs(IMPORTS),
        &DocSetInput::new(),
        [uuid_importer()],
    );
    assert_eq!(
        checked,
        Ok(()),
        "an example may import an extension the importer installs beside the one checked"
    );
}

#[test]
fn check_extension_names_the_configuration_lacking_the_extension() {
    let elsewhere = geometry::extension(false)
        .rename("elsewhere")
        .expect("a valid name");
    let failures = failures(check_extension(
        geometry::docs(""),
        [geometry::extension(false), elsewhere],
    ));
    assert_eq!(
        problems(&failures),
        [(at(None), Problem::Unregistered { importer: 2 })],
        "the second configuration, installed as `ext.elsewhere`, provides no `ext.geometry`"
    );
}

#[test]
fn check_extension_with_importers_fails_an_input_already_holding_the_documentation() {
    let input = DocSetInput::new().with_extension(geometry::docs(""));
    let failures = failures(check_extension_with_importers(
        geometry::docs(""),
        &input,
        [geometry_importer()],
    ));
    assert_eq!(
        problems(&failures),
        [(at(None), Problem::DuplicateDocument)],
        "the documentation checked is added to the input"
    );
}

/// The documentation of `ext.compass`, which no importer here installs, with an example that fails.
fn compass_docs() -> ModuleMarkdown {
    ModuleMarkdown::new(MarkdownSource::new(
        "compass",
        "the compass docs",
        r"# Compass

Directions.

## `north`

Up.

```frost
1 + 1
#= {result: 3}
```
",
    ))
}

#[test]
fn an_extension_s_check_checks_its_documents_alone() {
    // The input's other documentation is there for links to point to: its examples, its coverage,
    // and the registration of its module are not checked.
    let input = DocSetInput::new().with_extension(compass_docs());
    let checked = check_extension_with_importers(geometry::docs(""), &input, [geometry_importer()]);
    assert_eq!(checked, Ok(()));
}

#[test]
fn check_host_checks_every_documented_module_is_registered_the_standard_library_included() {
    let complete = Stdlib::complete(StdlibConfig::default());
    let contained = Stdlib::contained(StdlibConfig::default());
    // In path order, as the check reports.
    let mut lacked: Vec<String> = complete
        .modules()
        .iter()
        .map(StdlibModule::name)
        .filter(|name| contained.modules().iter().all(|kept| kept.name() != *name))
        .map(|name| format!("std.{name}"))
        .collect();
    lacked.sort();
    assert!(
        !lacked.is_empty(),
        "the contained library lacks some module"
    );
    let importer = ImporterBuilder::new().with_stdlib(contained).build();
    let input = DocSetInput::new().with_stdlib(&complete);
    let found: Vec<(Location, Problem)> = match check_host(&input, &importer) {
        Ok(()) => panic!("the check passes, but should fail"),
        Err(error) => error
            .failures()
            .iter()
            .map(|failure| (failure.location.clone(), failure.problem.clone()))
            .collect(),
    };
    let expected: Vec<(Location, Problem)> = lacked
        .iter()
        .map(|path| {
            let place = Location {
                document: DocumentId::Module { path: path.clone() },
                item: None,
            };
            (place, Problem::Unregistered { importer: 1 })
        })
        .collect();
    assert_eq!(
        found, expected,
        "each standard library module documented but not installed fails; none of their documents is checked"
    );
}

#[test]
#[should_panic(expected = "at least one configuration")]
fn check_extension_panics_without_a_configuration() {
    let _ = check_extension(geometry::docs(""), Vec::<Extension>::new());
}

#[test]
#[should_panic(expected = "at least one importer")]
fn check_extension_with_importers_panics_without_an_importer() {
    let _ = check_extension_with_importers(
        geometry::docs(""),
        &DocSetInput::new(),
        Vec::<Arc<Importer>>::new(),
    );
}
