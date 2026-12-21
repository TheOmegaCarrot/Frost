//! Where a set's modules mount: a module's name (`Problem::MisnamedModule`), and a module given twice
//! (`Problem::DuplicateDocument`).

use frostlang::stdlib::StdlibConfig;
use frostlang::{DocSetInput, MarkdownSource, ModuleMarkdown, Stdlib};
use frostlang_doc::{DocSet, DocumentId, Location, Problem};

/// The documentation of a module named `name`, its Markdown labeled `origin`.
fn module(name: &str, origin: &str) -> ModuleMarkdown {
    let markdown = r"# Module

A module.
";
    ModuleMarkdown::new(MarkdownSource::new(
        name.to_string(),
        origin.to_string(),
        markdown,
    ))
}

/// The place of the module at `path`.
fn module_at(path: &str) -> Location {
    Location {
        document: DocumentId::Module {
            path: path.to_string(),
        },
        item: None,
    }
}

/// The origin, location, and problem of each failure of building `input`, which should fail.
fn build_failures(input: &DocSetInput) -> Vec<(String, Location, Problem)> {
    match DocSet::build(input) {
        Ok(_) => panic!("the set builds, but should fail"),
        Err(error) => error
            .failures()
            .iter()
            .map(|failure| {
                let origin = failure.origin.to_string();
                (origin, failure.location.clone(), failure.problem.clone())
            })
            .collect(),
    }
}

/// Names no module may have: not identifier-like, or a keyword.
/// Two are named like the paths of a standard library module and an extension.
const NOT_MODULE_NAMES: [&str; 7] = [
    "",
    "geo metry",
    "geometry.units",
    "std.math",
    "ext.uuid",
    "1st",
    "if",
];

#[test]
fn an_extension_whose_name_is_not_identifier_like_or_is_a_keyword_is_misnamed() {
    let input = NOT_MODULE_NAMES
        .into_iter()
        .fold(DocSetInput::new(), |input, name| {
            input.with_extension(module(name, name))
        });
    let expected: Vec<(String, Location, Problem)> = NOT_MODULE_NAMES
        .into_iter()
        .map(|name| {
            let place = module_at(&format!("ext.{name}"));
            (name.to_string(), place, Problem::MisnamedModule)
        })
        .collect();
    assert_eq!(
        build_failures(&input),
        expected,
        "each misnamed extension is reported, at the path it would mount at"
    );
}

#[test]
fn a_component_whose_name_is_not_identifier_like_or_is_a_keyword_is_misnamed() {
    let input = NOT_MODULE_NAMES
        .into_iter()
        .fold(DocSetInput::new(), |input, name| {
            input.with_component(module(name, name))
        });
    let expected: Vec<(String, Location, Problem)> = NOT_MODULE_NAMES
        .into_iter()
        .map(|name| (name.to_string(), module_at(name), Problem::MisnamedModule))
        .collect();
    assert_eq!(
        build_failures(&input),
        expected,
        "each misnamed component is reported, at the path it would mount at; \
         one named like a standard library module's path does not pass for one"
    );
}

#[test]
fn a_component_named_like_a_standard_library_module_s_path_is_misnamed_not_a_duplicate() {
    let stdlib = Stdlib::complete(StdlibConfig::default());
    let impostor = || module("std.math", "the impostor");
    for (order, input) in [
        (
            "before",
            DocSetInput::new()
                .with_component(impostor())
                .with_stdlib(&stdlib),
        ),
        (
            "after",
            DocSetInput::new()
                .with_stdlib(&stdlib)
                .with_component(impostor()),
        ),
    ] {
        assert_eq!(
            build_failures(&input),
            [(
                "the impostor".to_string(),
                module_at("std.math"),
                Problem::MisnamedModule
            )],
            "added {order} the standard library, the component is misnamed, and the real `std.math` builds"
        );
    }
}

#[test]
fn a_component_named_for_a_root_the_documentation_claims_is_misnamed() {
    let roots = ["std", "ext", "intro", "lang", "host"];
    let input = roots.into_iter().fold(DocSetInput::new(), |input, root| {
        input.with_component(module(root, root))
    });
    let expected: Vec<(String, Location, Problem)> = roots
        .into_iter()
        .map(|root| (root.to_string(), module_at(root), Problem::MisnamedModule))
        .collect();
    assert_eq!(build_failures(&input), expected);
}

#[test]
fn an_extension_may_be_named_for_a_root_the_documentation_claims() {
    // Mounted under `ext`, the name claims no root.
    let roots = ["std", "ext", "intro", "lang", "host"];
    let input = roots.into_iter().fold(DocSetInput::new(), |input, root| {
        input.with_extension(module(root, root))
    });
    let set = DocSet::build(&input).unwrap_or_else(|error| panic!("the set builds: {error}"));
    let paths: Vec<&str> = set.modules().map(|(path, _)| path).collect();
    assert_eq!(
        paths,
        ["ext.ext", "ext.host", "ext.intro", "ext.lang", "ext.std"]
    );
}

#[test]
fn a_misnamed_module_reads_as_the_names_a_module_may_have() {
    let failures =
        build_failures(&DocSetInput::new().with_component(module("host", "the host docs")));
    let [(_, _, problem)] = failures.as_slice() else {
        panic!("one failure, not {failures:?}");
    };
    assert_eq!(
        problem.to_string(),
        "a module's name is identifier-like and not a keyword, \
         and a host component is not named `std`, `ext`, `intro`, `lang`, or `host`"
    );
}

#[test]
fn a_module_given_twice_fails_at_the_second() {
    for (method, path, input) in [
        (
            "with_extension",
            "ext.geometry",
            DocSetInput::new()
                .with_extension(module("geometry", "the first"))
                .with_extension(module("geometry", "the second")),
        ),
        (
            "with_component",
            "geometry",
            DocSetInput::new()
                .with_component(module("geometry", "the first"))
                .with_component(module("geometry", "the second")),
        ),
    ] {
        assert_eq!(
            build_failures(&input),
            [(
                "the second".to_string(),
                module_at(path),
                Problem::DuplicateDocument
            )],
            "a module added twice by `{method}` is reported once, where the second would mount"
        );
    }
}

#[test]
fn a_standard_library_given_twice_gives_each_of_its_modules_twice() {
    let stdlib = Stdlib::complete(StdlibConfig::default());
    let input = DocSetInput::new().with_stdlib(&stdlib).with_stdlib(&stdlib);
    let failures = build_failures(&input);
    let expected: Vec<(Location, Problem)> = stdlib
        .modules()
        .iter()
        .map(|module| {
            let place = module_at(&format!("std.{}", module.name()));
            (place, Problem::DuplicateDocument)
        })
        .collect();
    let found: Vec<(Location, Problem)> = failures
        .into_iter()
        .map(|(_, place, problem)| (place, problem))
        .collect();
    assert_eq!(found, expected, "every module of the second is a duplicate");
}

#[test]
fn an_extension_and_a_component_may_share_a_name() {
    let input = DocSetInput::new()
        .with_extension(module("geometry", "the extension"))
        .with_component(module("geometry", "the component"));
    let set = DocSet::build(&input).unwrap_or_else(|error| panic!("the set builds: {error}"));
    let paths: Vec<&str> = set.modules().map(|(path, _)| path).collect();
    assert_eq!(
        paths,
        ["ext.geometry", "geometry"],
        "they mount at different paths"
    );
}
