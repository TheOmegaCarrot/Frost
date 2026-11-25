//! Checking documentation against the modules it documents.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use frostlang::bytecode::GLOBAL_NAMES;
use frostlang::stdlib::StdlibConfig;
use frostlang::{Docs, Extension, Importer, ImporterBuilder, Stdlib};

use crate::docset::{Completeness, DocSet, ModuleDocs, References};
use crate::failure::{CheckError, Failure, Problem};
use crate::items::Items;
use crate::place::{Document, Location};
use crate::run::{self, Fixture};
use crate::walk::FoundExample;

/// Checks `docs`, the documentation of the module a script imports by `path`, against that module in each of `configurations`.
///
/// Each configuration is an [`Importer`] providing the module, the standard library, and anything else its examples need.
/// The checks:
///
/// - Every Function and Opaque of the module, in any configuration, has an entry.
///   A namespace Map or a constant may have one.
/// - Every entry names something in the module, in some configuration.
///   The members of a type that is not in the module are checked only by the checks below.
/// - Every tested example matches its expectation in some configuration,
///   run in a fresh VM importing from that configuration, with the module bound to the name of `docs`.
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
pub fn check(docs: &Docs, path: &str, configurations: &[Arc<Importer>]) -> Result<(), CheckError> {
    let document = Document::Module {
        path: path.to_string(),
    };
    // The modules the links may point to: every module the configurations provide,
    // with the documentation being checked in place of any at its path.
    let mut provided: BTreeMap<&str, &Docs> = BTreeMap::new();
    for module in configurations
        .iter()
        .flat_map(|importer| importer.modules())
    {
        if let Some(module_docs) = module.docs() {
            provided.entry(module.path()).or_insert(module_docs);
        }
    }
    provided.insert(path, docs);
    let modules = provided
        .into_iter()
        .map(|(module_path, module_docs)| ModuleDocs {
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
                let binding = (docs.name().to_string(), registered.content().clone());
                let fixture = Fixture {
                    importer: Arc::clone(importer),
                    binding: Some(binding),
                };
                fixtures.push((configuration, fixture));
            }
            None => failures.push(Failure {
                origin: docs.source().clone(),
                location: Location {
                    document: document.clone(),
                    item: None,
                },
                problem: Problem::Unregistered { configuration },
            }),
        }
    }
    failures.extend(document_failures(&set, &document, Some(&items), &fixtures));
    CheckError::unless_any(failures)
}

/// Checks `docs`, the documentation of the extension imported as `ext.<name>`, as [`check`] does,
/// against each of `configurations` of the extension.
///
/// Each configuration is installed, on its own, in an [`Importer`] with the [complete](Stdlib::complete) standard library.
pub fn check_extension(
    docs: &Docs,
    configurations: impl IntoIterator<Item = Extension>,
) -> Result<(), CheckError> {
    let importers: Vec<Arc<Importer>> = configurations
        .into_iter()
        .map(|extension| {
            stdlib_importer()
                .with_extension(extension)
                .expect("an importer with no extensions accepts any")
                .build()
        })
        .collect();
    check(docs, &format!("ext.{}", docs.name()), &importers)
}

/// Checks the core's own documentation: the globals, the pages about the language, and each standard library module.
///
/// Each module is checked as [`check`] does, against the [complete](Stdlib::complete) standard library.
/// The globals are checked the same way, against the functions every script may call.
/// The examples of the language pages are run, and their links resolved.
/// Links into extensions are left for checking the whole documentation, as for [`check`].
pub fn check_core() -> Result<(), CheckError> {
    let importer = stdlib_importer().build();
    let std_modules = importer.modules().iter().filter_map(|module| {
        Some(ModuleDocs {
            path: module.path().to_string(),
            docs: module.docs()?,
            items: None,
        })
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
    let mut failures = document_failures(&set, &Document::Globals, Some(&global_items), &fixtures);
    for page in set.pages() {
        let document = Document::Page {
            name: page.name.clone(),
        };
        failures.extend(document_failures(&set, &document, None, &fixtures));
    }
    for module in importer.modules() {
        let Some(docs) = module.docs() else {
            continue;
        };
        if let Err(CheckError(module_failures)) =
            check(docs, module.path(), std::slice::from_ref(&importer))
        {
            failures.extend(module_failures);
        }
    }
    CheckError::unless_any(failures)
}

/// An importer builder with the complete standard library, as the checks' examples have.
fn stdlib_importer() -> ImporterBuilder {
    ImporterBuilder::new().with_stdlib(Stdlib::complete(StdlibConfig::default()))
}

/// The failures of `document`, one of `set`'s:
/// of its coverage of `items`, if given; of its examples, run against each of `fixtures`; and of its links.
fn document_failures(
    set: &DocSet,
    document: &Document,
    items: Option<&Items>,
    fixtures: &[(u32, Fixture)],
) -> Vec<Failure> {
    let contents = set.contents(document);
    let origin = set.origin(document);
    let failure = |item: Option<&str>, problem| Failure {
        origin: origin.clone(),
        location: Location {
            document: document.clone(),
            item: item.map(str::to_string),
        },
        problem,
    };
    let mut failures = Vec::new();
    if let Some(items) = items {
        let documented: BTreeSet<&str> = contents.documented().collect();
        failures.extend(items.undocumented(&documented).map(|item| {
            let problem = Problem::Undocumented {
                item: item.to_string(),
            };
            failure(None, problem)
        }));
        failures.extend(
            contents
                .entries
                .iter()
                .filter(|entry| items.names_nothing(entry.path, entry.member_of))
                .map(|entry| failure(Some(entry.path), Problem::NamesNothing)),
        );
    }
    failures.extend(contents.examples.iter().filter_map(|example| {
        let problem = example_problem(example, fixtures)?;
        Some(failure(example.item, problem))
    }));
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
