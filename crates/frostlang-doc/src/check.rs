//! Checking documentation against the modules it documents.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use frostlang::bytecode::GLOBAL_NAMES;
use frostlang::stdlib::StdlibConfig;
use frostlang::{Docs, Extension, Importer, ImporterBuilder, Stdlib};

use crate::docset::{Completeness, DocSet, ModuleToAssemble, References};
use crate::failure::{CheckError, Failure, Problem};
use crate::items::Items;
use crate::place::{Document, Location};
use crate::run::{self, Fixture};
use crate::walk::FoundExample;

/// Checks `docs`, the documentation of the module a script imports by `path`, against that module in each of `configurations`.
///
/// `docs` is the module's own document, then one for each namespace documented in a document of its own,
/// as [`Extension::with_docs`] takes them.
/// Each configuration is an [`Importer`] providing the module, the standard library, and anything else its examples need.
/// The checks:
///
/// - Each namespace document is named for the module and a namespace the module has in some configuration, as `formats.json` beside `formats`.
///   Each entry is in the document of the innermost namespace holding it that has one, and otherwise in the module's own.
///   Each type is documented once among them, in any of them, with its members.
/// - Every Function and Opaque of the module, in any configuration, has an entry.
///   A namespace Map or a constant may have one.
/// - Every entry names something in the module, in some configuration.
///   A type's members are checked against the module only when the type is named like one of its namespace Maps,
///   as a closure bundle the module holds; any other type's members only by the checks below.
/// - Every tested example matches its expectation in some configuration,
///   run in a fresh VM importing from that configuration, with the module bound to the name of its own document.
///   It runs under a budget of calls, so that one that never ends fails.
///   The VM is fresh, but the configuration's modules are not:
///   a module holding state, such as `std.random`'s shared generator, carries it from one example to the next, in document order.
/// - Every illustrative example is valid Frost syntax.
/// - Every Frost link resolves (see [`DocSet::resolve`]) among the core's documentation and that of every module in the configurations.
///   A link into a standard library module or extension with no documentation in the configurations is not checked here,
///   but by checking the whole documentation, as [`DocSet::complete`] assembles it.
///   A link to a standard library module that does not exist fails.
///
/// The check reads the documentation of every module the configurations provide, failing if any cannot be read.
///
/// For an extension imported as `ext.<name>`, [`check_extension`] is shorter.
///
/// # Panics
///
/// If `docs` is empty: a module's documentation has at least its own document.
pub fn check(
    docs: &[Docs],
    path: &str,
    configurations: &[Arc<Importer>],
) -> Result<(), CheckError> {
    let [own_docs, ..] = docs else {
        panic!("a module's documentation has at least its own document");
    };
    let own = Document::Module {
        path: path.to_string(),
    };
    // The modules the links may point to: every module the configurations provide,
    // with the documentation being checked in place of any at its path.
    let mut provided: BTreeMap<&str, &[Docs]> = BTreeMap::new();
    for module in configurations
        .iter()
        .flat_map(|importer| importer.modules())
        .filter(|module| !module.docs().is_empty())
    {
        provided.entry(module.path()).or_insert(module.docs());
    }
    provided.insert(path, docs);
    let modules = provided
        .into_iter()
        .map(|(module_path, module_docs)| ModuleToAssemble {
            path: module_path.to_string(),
            docs: module_docs,
            items: None,
        });
    let set = DocSet::assemble(modules, Completeness::Partial)?;

    let mut failures = Vec::new();
    let mut items = Items::default();
    let mut fixtures = Vec::new();
    for (configuration, importer) in (1..).zip(configurations) {
        match importer
            .modules()
            .iter()
            .find(|module| module.path() == path)
        {
            Some(registered) => {
                items.add(Items::of_content(registered.content()));
                let binding = (own_docs.name().to_string(), registered.content().clone());
                let fixture = Fixture {
                    importer: Arc::clone(importer),
                    binding: Some(binding),
                };
                fixtures.push((configuration, fixture));
            }
            None => failures.push(Failure {
                origin: own_docs.source().clone(),
                location: Location {
                    document: own.clone(),
                    item: None,
                },
                problem: Problem::Unregistered { configuration },
            }),
        }
    }
    failures.extend(coverage_failures(&set, &own, &items));
    for document in set.documents_of(&own) {
        failures.extend(document_failures(&set, &document, &fixtures));
    }
    CheckError::unless_any(failures)
}

/// Checks `docs`, the documentation of the extension imported as `ext.<name>`, as [`check`] does,
/// against each of `configurations` of the extension.
/// `<name>` is the name of the extension's own document, the first of `docs`.
///
/// Each configuration is installed, on its own, in an [`Importer`] with the [complete](Stdlib::complete) standard library.
///
/// # Panics
///
/// If `docs` is empty, as [`check`] does.
pub fn check_extension(
    docs: &[Docs],
    configurations: impl IntoIterator<Item = Extension>,
) -> Result<(), CheckError> {
    // With no documentation, `check` panics, whatever the path.
    let name = docs.first().map_or("", Docs::name);
    let importers: Vec<Arc<Importer>> = configurations
        .into_iter()
        .map(|extension| {
            stdlib_importer()
                .with_extension(extension)
                .expect("an importer with no extensions accepts any")
                .build()
        })
        .collect();
    check(docs, &format!("ext.{name}"), &importers)
}

/// Checks the core's own documentation: the globals, the pages about the language, and each standard library module.
///
/// Each module is checked as [`check`] does, against the [complete](Stdlib::complete) standard library.
/// The globals are checked the same way, against the functions every script may call.
/// The examples of the pages about the language are run, and their links resolved.
/// Links into extensions are left for checking the whole documentation, as for [`check`].
pub fn check_core() -> Result<(), CheckError> {
    let importer = stdlib_importer().build();
    let std_modules = importer
        .modules()
        .iter()
        .filter(|module| !module.docs().is_empty())
        .map(|module| ModuleToAssemble {
            path: module.path().to_string(),
            docs: module.docs(),
            items: None,
        });
    let set = DocSet::assemble(std_modules, Completeness::Partial)?;
    let fixtures = [(
        1,
        Fixture {
            importer: Arc::clone(&importer),
            binding: None,
        },
    )];

    let global_items = Items::of_functions(GLOBAL_NAMES.iter().copied());
    let mut failures = coverage_failures(&set, &Document::Globals, &global_items);
    let core_documents = set
        .documents()
        .map(|(document, _)| document)
        .filter(|document| matches!(document, Document::Globals | Document::Page { .. }));
    for document in core_documents {
        failures.extend(document_failures(&set, &document, &fixtures));
    }
    for module in importer.modules() {
        if module.docs().is_empty() {
            continue;
        }
        if let Err(CheckError(module_failures)) = check(
            module.docs(),
            module.path(),
            std::slice::from_ref(&importer),
        ) {
            failures.extend(module_failures);
        }
    }
    CheckError::unless_any(failures)
}

/// An importer builder with the complete standard library, as the checks' examples have.
fn stdlib_importer() -> ImporterBuilder {
    ImporterBuilder::new().with_stdlib(Stdlib::complete(StdlibConfig::default()))
}

/// The failures of `scope`'s documentation, the globals' or a module's, to cover `items`:
/// items needing an entry without one, entries naming nothing, and namespace documents of namespaces the module lacks.
fn coverage_failures(set: &DocSet, scope: &Document, items: &Items) -> Vec<Failure> {
    let failure = |document: &Document, item: Option<&str>, problem| Failure {
        origin: set.origin(document).clone(),
        location: Location {
            document: document.clone(),
            item: item.map(str::to_string),
        },
        problem,
    };
    let documents: Vec<_> = set
        .documents_of(scope)
        .into_iter()
        .map(|document| {
            let contents = set.walk(&document);
            (document, contents)
        })
        .collect();
    // Only an entry documents an item; a type documents a kind of value, even one named like an item.
    let documented: BTreeSet<&str> = documents
        .iter()
        .flat_map(|(_, contents)| contents.entries.iter().map(|entry| entry.path))
        .collect();
    let mut failures: Vec<Failure> = items
        .undocumented(&documented)
        .map(|item| {
            let problem = Problem::Undocumented {
                item: item.to_string(),
            };
            failure(scope, None, problem)
        })
        .collect();
    for (document, contents) in &documents {
        if let Document::Namespace { namespace, .. } = document
            && !items.has_namespace(namespace)
        {
            failures.push(failure(document, None, Problem::UnknownNamespace));
        }
        failures.extend(
            contents
                .entries
                .iter()
                .filter(|entry| items.names_nothing(entry.path, entry.member_of))
                .map(|entry| failure(document, Some(entry.path), Problem::NamesNothing)),
        );
    }
    failures
}

/// The failures of `document`, one of `set`'s: of its examples, run against each of `fixtures`, and of its links.
fn document_failures(
    set: &DocSet,
    document: &Document,
    fixtures: &[(u32, Fixture)],
) -> Vec<Failure> {
    let contents = set.walk(document);
    let origin = set.origin(document);
    let mut failures: Vec<Failure> = contents
        .examples
        .iter()
        .filter_map(|example| {
            let problem = example_problem(example, fixtures)?;
            Some(Failure {
                origin: origin.clone(),
                location: Location {
                    document: document.clone(),
                    item: example.item.map(str::to_string),
                },
                problem,
            })
        })
        .collect();
    failures.extend(set.link_failures(document, &mut References::default()));
    failures
}

/// What is wrong with `example`, or `None` if it passes:
/// an illustrative example parses, and a tested one matches its expectation in any of `fixtures`.
fn example_problem(example: &FoundExample, fixtures: &[(u32, Fixture)]) -> Option<Problem> {
    let ordinal = example.ordinal;
    match example.expect {
        None => {
            let message = run::parse(example.code).err()?;
            Some(Problem::Unparsable { ordinal, message })
        }
        Some(expect) => {
            let reasons = example_reasons(example.code, expect, fixtures)?;
            Some(Problem::FailedExample { ordinal, reasons })
        }
    }
}

/// Why the example `code` fails `expect` in each of `fixtures`, or `None` if it passes in any.
/// With no fixtures, there is nothing to run it against, and so nothing to report.
fn example_reasons(
    code: &str,
    expect: &crate::Expectation,
    fixtures: &[(u32, Fixture)],
) -> Option<Vec<String>> {
    let mut reasons = Vec::new();
    for (configuration, fixture) in fixtures {
        match run::run(code, expect, fixture) {
            Ok(()) => return None,
            Err(reason) if fixtures.len() == 1 => reasons.push(reason),
            Err(reason) => reasons.push(format!("in configuration {configuration}, {reason}")),
        }
    }
    (!reasons.is_empty()).then_some(reasons)
}
