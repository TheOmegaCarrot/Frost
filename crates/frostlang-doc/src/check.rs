//! Checking documentation against the modules it documents.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use frostlang::stdlib::StdlibConfig;
use frostlang::{Extension, Importer, ImporterBuilder, MapKey, MarkdownSource, Stdlib, Value};

use crate::assembly::{Assembly, ModuleToAssemble};
use crate::documents::{Completeness, ModuleKind, module_id, page_id};
use crate::failure::{DocError, Failure, Problem};
use crate::items::{ItemKind, Items};
use crate::place::{DocumentId, PageFamily};
use crate::resolve::path_within;
use crate::run::{self, Fixture};
use crate::signature::{self, Misfit};
use crate::walk::{FoundEntry, FoundExample};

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
/// - Every entry for a Function of the module has a signature, and no entry for anything else has one.
///   A signature calls the path the document's examples call the entry by (see [`Problem::SignaturePathMismatch`]),
///   and its lines fit the Function's arity, in the first configuration holding it:
///   for exactly `n` arguments, every line has `n` names and no rest;
///   for `a` to `b`, every line has `a` to `b` names and no rest, one of them `a` and one `b`;
///   for at least `n`, a line has `n` names then a rest, a line with a rest has exactly `n` names before it, and one without, at least `n`.
///   A type's member naming nothing in the module, such as a member of a closure bundle a function returns, needs no signature,
///   and one it has is checked only for its path.
/// - Every tested example matches its expectation in some configuration,
///   run in a fresh VM importing from that configuration, with the module bound to the name of its own document,
///   or, in a namespace's document, the namespace bound to its own name (`json`, in the document of `formats.json`).
///   It runs under a budget of calls, so that one that never ends fails.
///   The VM is fresh, but the configuration's modules are not:
///   a module holding state, such as `std.random`'s shared generator, carries it from one example to the next, in document order.
/// - Every illustrative example is valid Frost syntax.
/// - Every Frost link resolves (see [`DocSet::resolve`](crate::DocSet::resolve)) among the core's documentation and that of every module in the configurations.
///   A link into a standard library module or extension with no documentation in the configurations is not checked here,
///   but by checking the whole documentation, as [`DocSet::complete`](crate::DocSet::complete) does.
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
    docs: &[MarkdownSource],
    path: &str,
    configurations: &[Arc<Importer>],
) -> Result<(), DocError> {
    let [own_docs, ..] = docs else {
        panic!("a module's documentation has at least its own document");
    };
    // The modules the links may point to: every module the configurations provide,
    // with the documentation being checked in place of any at its path.
    let mut provided: BTreeMap<&str, &[MarkdownSource]> = BTreeMap::new();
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
    let assembly = Assembly::new(modules, &[], Completeness::Partial)?;
    DocError::unless_any(module_failures(&assembly, own_docs, path, configurations))
}

/// The failures of the documentation of the module at `path`, one of `assembly`'s, whose own document is `own_docs`,
/// against that module in each of `configurations`, as [`check`] checks it.
fn module_failures(
    assembly: &Assembly,
    own_docs: &MarkdownSource,
    path: &str,
    configurations: &[Arc<Importer>],
) -> Vec<Failure> {
    let own = module_id(path);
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
            None => failures.push(Failure::at(
                own_docs.origin(),
                own.clone(),
                None,
                Problem::Unregistered { configuration },
            )),
        }
    }
    failures.extend(coverage_failures(assembly, &own, &items));
    for document in assembly.documents_of(&own) {
        let fixtures = fixtures_of(&document, &fixtures);
        failures.extend(document_failures(assembly, &document, &fixtures));
        failures.extend(signature_failures(assembly, &document, &items));
    }
    failures
}

/// The fixtures `document`'s examples run against: the module's, except that a namespace's document binds the namespace
/// by its own name, as a script importing it would (`json`, for `ext.formats.json`).
/// A configuration lacking the namespace binds nothing.
fn fixtures_of(document: &DocumentId, fixtures: &[(u32, Fixture)]) -> Vec<(u32, Fixture)> {
    let namespace = match document {
        DocumentId::Namespace { namespace, .. } => Some(namespace.as_str()),
        _ => None,
    };
    fixtures
        .iter()
        .map(|(configuration, fixture)| {
            let binding = match namespace {
                None => fixture.binding.clone(),
                Some(namespace) => fixture
                    .binding
                    .as_ref()
                    .and_then(|(_, module)| namespace_binding(module, namespace)),
            };
            let fixture = Fixture {
                importer: Arc::clone(&fixture.importer),
                binding,
            };
            (*configuration, fixture)
        })
        .collect()
}

/// The namespace at the `.`-separated `namespace` path within `module`, named by its last segment, if `module` has it.
fn namespace_binding(module: &Value, namespace: &str) -> Option<(String, Value)> {
    let value = namespace
        .split('.')
        .try_fold(module, |value, segment| match value {
            Value::Map(map) => map.get(&MapKey::from(segment)),
            _ => None,
        })?;
    Some((namespace_name(namespace).to_string(), value.clone()))
}

/// The name a namespace's document binds the namespace at the `.`-separated `namespace` path to: its last segment.
fn namespace_name(namespace: &str) -> &str {
    namespace
        .rsplit_once('.')
        .map_or(namespace, |(_, last)| last)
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
    docs: &[MarkdownSource],
    configurations: impl IntoIterator<Item = Extension>,
) -> Result<(), DocError> {
    // With no documentation, `check` panics, whatever the path.
    let name = docs.first().map_or("", MarkdownSource::name);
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

/// Checks a host's own documentation, together: `pages`, its own pages (see [`DocSet::from_importer_with_host_pages`](crate::DocSet::from_importer_with_host_pages)),
/// and the documentation of each of its host components that `importer` provides (see [`HostComponent`](frostlang::HostComponent)).
///
/// - Each page reads, and is named by the rules for a page's name (see [`DocSet::from_importer_with_host_pages`](crate::DocSet::from_importer_with_host_pages)).
/// - Every tested example of a page matches its expectation, run as [`check`] runs a module's, against `importer` with nothing bound.
/// - Each host component's documentation is checked as [`check`] checks a module's, against `importer` alone.
/// - Every illustrative example is valid Frost syntax.
/// - Every Frost link, of the pages and of the components' documentation, resolves (see [`DocSet::resolve`](crate::DocSet::resolve))
///   among the core's documentation, that of every module `importer` provides, and `pages`.
///   As for [`check`], a link into a standard library module or extension with no documentation in `importer` is not checked here.
///
/// The check reads the documentation of every module `importer` provides, failing if any cannot be read.
pub fn check_host(pages: &[MarkdownSource], importer: &Arc<Importer>) -> Result<(), DocError> {
    let documented = || {
        importer
            .modules()
            .iter()
            .filter(|module| !module.docs().is_empty())
    };
    let modules = documented().map(|module| ModuleToAssemble {
        path: module.path().to_string(),
        docs: module.docs(),
        items: None,
    });
    let assembly = Assembly::new(modules, pages, Completeness::Partial)?;
    let fixtures = [(
        1,
        Fixture {
            importer: Arc::clone(importer),
            binding: None,
        },
    )];
    let mut failures: Vec<Failure> = assembly
        .documents
        .pages_of(PageFamily::Host)
        .iter()
        .flat_map(|page| {
            let document = page_id(PageFamily::Host, &page.name);
            document_failures(&assembly, &document, &fixtures)
        })
        .collect();
    let components =
        documented().filter(|module| ModuleKind::of(module.path()) == ModuleKind::Host);
    for component in components {
        let [own_docs, ..] = component.docs() else {
            unreachable!("only documented modules are listed")
        };
        failures.extend(module_failures(
            &assembly,
            own_docs,
            component.path(),
            std::slice::from_ref(importer),
        ));
    }
    DocError::unless_any(failures)
}

/// Checks the core's own documentation: the globals, the pages about the language, and each standard library module.
///
/// Each module is checked as [`check`] does, against the [complete](Stdlib::complete) standard library.
/// The globals are checked the same way, against the functions every script may call.
/// The examples of the pages about the language are run, and their links resolved.
/// Links into extensions are left for checking the whole documentation, as for [`check`].
pub fn check_core() -> Result<(), DocError> {
    let importer = stdlib_importer().build();
    // This assembly holds no host pages; the filter names the core families so a future family is considered here.
    let std_modules = importer
        .modules()
        .iter()
        .filter(|module| !module.docs().is_empty())
        .map(|module| ModuleToAssemble {
            path: module.path().to_string(),
            docs: module.docs(),
            items: None,
        });
    let assembly = Assembly::new(std_modules, &[], Completeness::Partial)?;
    let fixtures = [(
        1,
        Fixture {
            importer: Arc::clone(&importer),
            binding: None,
        },
    )];

    let global_items = assembly
        .items_of(&DocumentId::Globals)
        .expect("an assembly holds the globals' items");
    let mut failures = coverage_failures(&assembly, &DocumentId::Globals, global_items);
    let core_documents = assembly
        .documents
        .iter()
        .map(|(document, _)| document)
        .filter(|document| {
            matches!(
                document,
                DocumentId::Globals
                    | DocumentId::Page {
                        family: PageFamily::Introduction | PageFamily::Language,
                        ..
                    }
            )
        });
    for document in core_documents {
        failures.extend(document_failures(&assembly, &document, &fixtures));
    }
    failures.extend(signature_failures(
        &assembly,
        &DocumentId::Globals,
        global_items,
    ));
    for module in importer.modules() {
        if module.docs().is_empty() {
            continue;
        }
        if let Err(DocError(module_failures)) = check(
            module.docs(),
            module.path(),
            std::slice::from_ref(&importer),
        ) {
            failures.extend(module_failures);
        }
    }
    DocError::unless_any(failures)
}

/// An importer builder with the complete standard library, as the checks' examples have.
fn stdlib_importer() -> ImporterBuilder {
    ImporterBuilder::new().with_stdlib(Stdlib::complete(StdlibConfig::default()))
}

/// The failures of `scope`'s documentation, the globals' or a module's, to cover `items`:
/// items needing an entry without one, entries naming nothing, and namespace documents of namespaces the module lacks.
fn coverage_failures(assembly: &Assembly, scope: &DocumentId, items: &Items) -> Vec<Failure> {
    let failure = |document: &DocumentId, item: Option<&str>, problem| {
        Failure::at(assembly.origin(document), document.clone(), item, problem)
    };
    let documents: Vec<_> = assembly
        .documents_of(scope)
        .into_iter()
        .map(|document| {
            let contents = assembly.walk(&document);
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
        if let DocumentId::Namespace { namespace, .. } = document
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

/// The failures of `document`, one of `assembly`'s: of its examples, run against each of `fixtures`, and of its links.
fn document_failures(
    assembly: &Assembly,
    document: &DocumentId,
    fixtures: &[(u32, Fixture)],
) -> Vec<Failure> {
    let contents = assembly.walk(document);
    let origin = assembly.origin(document);
    let mut failures: Vec<Failure> = contents
        .examples
        .iter()
        .filter_map(|example| {
            let problem = example_problem(example, fixtures)?;
            Some(Failure::at(origin, document.clone(), example.item, problem))
        })
        .collect();
    failures.extend(assembly.links(document).failures);
    failures
}

/// The failures of the signatures of `document`'s entries, `items` being those of the globals or of the module it documents.
fn signature_failures(assembly: &Assembly, document: &DocumentId, items: &Items) -> Vec<Failure> {
    let origin = assembly.origin(document);
    let name = &assembly
        .documents
        .get(document)
        .expect("the document is one of the assembly's")
        .name;
    let binding = EntryBinding::of(document, name);
    assembly
        .walk(document)
        .entries
        .iter()
        .flat_map(|entry| {
            signature_problems(&binding, entry, items)
                .into_iter()
                .map(|problem| Failure::at(origin, document.clone(), Some(entry.path), problem))
        })
        .collect()
}

/// What is wrong with the signature of `entry`, or with its lack of one,
/// `binding` being what its document's examples call its entries through.
fn signature_problems(binding: &EntryBinding, entry: &FoundEntry, items: &Items) -> Vec<Problem> {
    let kind = items.kind(entry.path);
    let Some(signature) = &entry.signature else {
        return match kind {
            Some(ItemKind::Function) => vec![Problem::MissingSignature],
            _ => Vec::new(),
        };
    };
    if let Some(kind) = kind
        && kind != ItemKind::Function
    {
        return vec![Problem::SignatureOnNonFunction { kind }];
    }
    let mut problems = Vec::new();
    let expected = binding.called_path(entry);
    if signature.path != expected {
        problems.push(Problem::SignaturePathMismatch {
            written: signature.path.to_string(),
            expected,
        });
    }
    // An entry naming nothing in the module has no arity to fit.
    let Some(arity) = items.arity(entry.path) else {
        return problems;
    };
    problems.extend(signature::misfits(signature.forms, arity).into_iter().map(
        |misfit| match misfit {
            Misfit::Form(form) => Problem::SignatureLineMisfit {
                line: form.written(signature.path),
                arity,
            },
            Misfit::Missing { count, rest } => Problem::SignatureLacksLine { count, rest, arity },
        },
    ));
    problems
}

/// What the examples of a document call its entries through, a type's members aside
/// (see [`Problem::SignaturePathMismatch`]).
enum EntryBinding<'a> {
    /// Nothing: they call an entry by its own path, as the globals' examples do.
    Unbound,
    /// The module, bound to the name of its own document: they call an entry by that name and its path.
    Module { name: &'a str },
    /// The namespace at the path `namespace`, bound to its own name:
    /// they call an entry by that name and its path within the namespace.
    Namespace { name: &'a str, namespace: &'a str },
}

impl<'a> EntryBinding<'a> {
    /// What the examples of `document`, named `name`, call its entries through.
    fn of(document: &'a DocumentId, name: &'a str) -> Self {
        match document {
            DocumentId::Globals | DocumentId::Page { .. } => Self::Unbound,
            DocumentId::Module { .. } => Self::Module { name },
            DocumentId::Namespace { namespace, .. } => Self::Namespace {
                name: namespace_name(namespace),
                namespace,
            },
        }
    }

    /// The path the examples call `entry` by.
    fn called_path(&self, entry: &FoundEntry) -> String {
        if entry.member_of.is_some() {
            return entry.path.to_string();
        }
        match self {
            Self::Unbound => entry.path.to_string(),
            Self::Module { name } => format!("{name}.{}", entry.path),
            Self::Namespace { name, namespace } => {
                // Arrangement places only an entry within the namespace in its document.
                let within = path_within(namespace, entry.path).unwrap_or(entry.path);
                format!("{name}.{within}")
            }
        }
    }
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
