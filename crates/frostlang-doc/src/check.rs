//! Checking documentation against the modules it documents.

use std::collections::BTreeSet;
use std::sync::Arc;

use frostlang::stdlib::StdlibConfig;
use frostlang::{
    DocSetInput, Extension, Importer, ImporterBuilder, MapKey, ModuleMarkdown, Stdlib, Value,
};

use crate::documents::{Documents, ModuleKind, module_id};
use crate::failure::{DocError, Failure, Problem};
use crate::live_items::LiveItems;
use crate::place::{DocumentId, PageFamily};
use crate::read_documents::Origins;
use crate::resolve::path_within;
use crate::run::{self, Fixture};
use crate::signature::{self, Misfit};
use crate::walk::{FoundEntry, FoundExample, FoundItem};
use crate::{DocSet, Link};

/// Checks `docs`, the documentation of an extension that requires no other, against the extension in each of `configurations`.
///
/// Each configuration is installed alone, in an [`Importer`] beside the [complete](Stdlib::complete) standard library,
/// and the documentation is checked among the core's and the complete standard library's, as [`check_extension_with_importers`] checks it.
/// So its examples can import, and its links point into, no module but the standard library's and the extension's own:
/// the documentation of an extension that requires another is checked by that function.
///
/// # Panics
///
/// If `configurations` is empty.
pub fn check_extension(
    docs: ModuleMarkdown,
    configurations: impl IntoIterator<Item = Extension>,
) -> Result<(), DocError> {
    let importers: Vec<Arc<Importer>> = configurations
        .into_iter()
        .map(|extension| {
            ImporterBuilder::new()
                .with_stdlib(complete_stdlib())
                .with_extension(extension)
                .expect("an importer with no extensions accepts any")
                .build()
        })
        .collect();
    assert!(
        !importers.is_empty(),
        "an extension is checked against at least one configuration"
    );
    let input = DocSetInput::new().with_stdlib(&complete_stdlib());
    check_extension_with_importers(docs, &input, importers)
}

/// Checks `docs`, an extension's documentation, against the extension in each of `importers`, which the caller builds:
/// for an extension that requires another.
///
/// `input` holds what the documentation links into, such as the standard library's documentation and each required extension's.
/// The check builds a set from `input` with `docs` added ([`DocSetInput::with_extension`]), failing as [`DocSet::build`](crate::DocSet::build) fails;
/// so an `input` already holding `docs` fails with [`Problem::DuplicateDocument`].
/// Each importer provides the extension, at `ext.<name>` (see [`ModuleMarkdown::name`]), everything its examples import,
/// and every module its documentation links into.
/// Only the extension's own documents are checked (see [Checking](crate#checking)): the rest of the set is there for links to point to.
///
/// # Panics
///
/// If `importers` is empty.
pub fn check_extension_with_importers(
    docs: ModuleMarkdown,
    input: &DocSetInput,
    importers: impl IntoIterator<Item = Arc<Importer>>,
) -> Result<(), DocError> {
    let importers: Vec<Arc<Importer>> = importers.into_iter().collect();
    assert!(
        !importers.is_empty(),
        "an extension is checked against at least one importer"
    );
    let path = format!("ext.{}", docs.name());
    let set = SetWithOrigins::build(&input.clone().with_extension(docs))?;
    DocError::unless_any(module_failures(&set, &path, &importers))
}

/// Checks what a host wrote, `input`, against what it installs, `importer`:
///
/// - `input` builds, failing as [`DocSet::build`](crate::DocSet::build) fails.
/// - The host pages' tested examples pass, run against `importer` with nothing bound, and their illustrative examples parse.
/// - The host pages' Frost links pass the checks on links (see [Checking](crate#checking)).
/// - Every module `input` documents is registered in `importer` at its path ([`Problem::Unregistered`]).
/// - Each host component's documentation passes a module's checks against `importer` (see [Checking](crate#checking)).
///
/// A module `importer` provides that `input` does not document is not a failure: what to document is the host's choice.
/// But the host's own documents cannot link into a module `input` does not document, even one `importer` provides.
/// For a standard library module, add its documentation with [`DocSetInput::with_stdlib`], or name the module in a code span instead.
/// The documentation of the core, of standard library modules, and of extensions is checked by their own crates, not here.
pub fn check_host(input: &DocSetInput, importer: &Arc<Importer>) -> Result<(), DocError> {
    let set = SetWithOrigins::build(input)?;
    let fixtures = [(
        1,
        Fixture {
            importer: Arc::clone(importer),
            binding: None,
        },
    )];
    let host_pages = set.documents.iter().filter(|(document, _)| {
        matches!(
            document,
            DocumentId::Page {
                family: PageFamily::Host,
                ..
            }
        )
    });
    let mut failures: Vec<Failure> = host_pages
        .flat_map(|(document, _)| document_failures(&set, document, &fixtures))
        .collect();
    for path in set.documents.modules() {
        if !registers(importer, path) {
            let problem = Problem::Unregistered { importer: 1 };
            failures.push(set.failure(&module_id(path), None, problem));
        } else if ModuleKind::of(path) == ModuleKind::Host {
            failures.extend(module_failures(&set, path, std::slice::from_ref(importer)));
        }
    }
    DocError::unless_any(failures)
}

/// Checks the core's own documentation: the globals, the introduction, the language reference,
/// and each standard library module, against the [complete](Stdlib::complete) standard library. For Frost's own tests.
///
/// Each module is checked as [Checking](crate#checking) describes, and the globals likewise,
/// against the functions every script may call.
/// The examples of the introduction's and the reference's pages are run with nothing bound.
pub fn check_core() -> Result<(), DocError> {
    let set = SetWithOrigins::build(&DocSetInput::new().with_stdlib(&complete_stdlib()))?;
    let importer = ImporterBuilder::new()
        .with_stdlib(complete_stdlib())
        .build();
    let fixtures = [(
        1,
        Fixture {
            importer: Arc::clone(&importer),
            binding: None,
        },
    )];
    let global_items = LiveItems::globals();
    let mut failures = coverage_failures(&set, &DocumentId::Globals, &global_items);
    // The filter names the core's families, so that a future family is considered here.
    let core_documents = set.documents.iter().filter(|(document, _)| {
        matches!(
            document,
            DocumentId::Globals
                | DocumentId::Page {
                    family: PageFamily::Introduction | PageFamily::Language,
                    ..
                }
        )
    });
    for (document, _) in core_documents {
        failures.extend(document_failures(&set, document, &fixtures));
    }
    failures.extend(entry_failures(&set, &DocumentId::Globals, &global_items));
    for path in set.documents.modules() {
        failures.extend(module_failures(&set, path, std::slice::from_ref(&importer)));
    }
    DocError::unless_any(failures)
}

/// The set a check builds, whose documents it then checks, with where each came from, to locate failures by.
struct SetWithOrigins {
    /// The set's documents, their links resolved.
    documents: Documents,
    origins: Origins,
}

impl SetWithOrigins {
    /// The set built from `input`, failing as [`DocSet::build`] fails.
    fn build(input: &DocSetInput) -> Result<Self, DocError> {
        let (set, origins) = DocSet::build_with_origins(input)?;
        Ok(Self {
            documents: set.documents,
            origins,
        })
    }

    /// The failure of `problem` at `item`, if any, in `document`, one of the set's.
    fn failure(&self, document: &DocumentId, item: Option<&str>, problem: Problem) -> Failure {
        Failure::at(&self.origins[document], document.clone(), item, problem)
    }
}

/// The complete standard library, in its default configuration, as the checks install and document it.
fn complete_stdlib() -> Stdlib {
    Stdlib::complete(StdlibConfig::default())
}

/// Whether `importer` registers a module at `path`.
fn registers(importer: &Importer, path: &str) -> bool {
    importer
        .modules()
        .iter()
        .any(|module| module.path() == path)
}

/// The failures of the documentation of the module at `path`, against that module in each of `importers`
/// (see [Checking](crate#checking)).
/// The module is one of `set`'s.
fn module_failures(set: &SetWithOrigins, path: &str, importers: &[Arc<Importer>]) -> Vec<Failure> {
    let own = module_id(path);
    // The examples of the module's own document call it by that document's name.
    let name = &set
        .documents
        .get(&own)
        .expect("the module is one of the set's")
        .name;
    let mut failures = Vec::new();
    let mut items = LiveItems::default();
    let mut fixtures = Vec::new();
    for (position, importer) in (1..).zip(importers) {
        match importer
            .modules()
            .iter()
            .find(|module| module.path() == path)
        {
            Some(registered) => {
                items.add(LiveItems::of_content(registered.content()));
                let binding = (name.clone(), registered.content().clone());
                let fixture = Fixture {
                    importer: Arc::clone(importer),
                    binding: Some(binding),
                };
                fixtures.push((position, fixture));
            }
            None => {
                let problem = Problem::Unregistered { importer: position };
                failures.push(set.failure(&own, None, problem));
            }
        }
    }
    failures.extend(coverage_failures(set, &own, &items));
    for document in set.documents.of_scope(&own) {
        let fixtures = fixtures_of(document, &fixtures);
        failures.extend(document_failures(set, document, &fixtures));
        failures.extend(entry_failures(set, document, &items));
    }
    failures
}

/// The fixtures `document`'s examples run against: the module's, except that a namespace's document binds the namespace
/// by its own name, as a script importing it would (`json`, for `ext.formats.json`).
/// An importer whose module lacks the namespace binds nothing.
fn fixtures_of(document: &DocumentId, fixtures: &[(u32, Fixture)]) -> Vec<(u32, Fixture)> {
    let namespace = document.namespace();
    fixtures
        .iter()
        .map(|(position, fixture)| {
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
            (*position, fixture)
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

/// The failures of `scope`'s documentation, the globals' or a module's, to cover `items`:
/// items needing an entry without one, entries naming nothing, and namespace documents of namespaces the module lacks.
fn coverage_failures(set: &SetWithOrigins, scope: &DocumentId, items: &LiveItems) -> Vec<Failure> {
    let documents: Vec<_> = set
        .documents
        .of_scope(scope)
        .map(|document| (document, set.documents.contents(document)))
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
            set.failure(scope, None, problem)
        })
        .collect();
    for (document, contents) in &documents {
        if let Some(namespace) = document.namespace()
            && !items.has_namespace(namespace)
        {
            failures.push(set.failure(document, None, Problem::UnknownNamespace));
        }
        failures.extend(
            contents
                .entries
                .iter()
                .filter(|entry| items.names_nothing(entry.path, entry.member_of))
                .map(|entry| set.failure(document, Some(entry.path), Problem::NamesNothing)),
        );
    }
    failures
}

/// The failures of `document`'s examples and links, checked against each of `fixtures` (see [Checking](crate#checking)).
/// The document is one of `set`'s.
fn document_failures(
    set: &SetWithOrigins,
    document: &DocumentId,
    fixtures: &[(u32, Fixture)],
) -> Vec<Failure> {
    let contents = set.documents.contents(document);
    let example_failures = contents.examples.iter().filter_map(|example| {
        let problem = example_problem(example, fixtures)?;
        Some(set.failure(document, example.item, problem))
    });
    let link_failures = contents.links.iter().filter_map(|found| {
        let importers = fixtures.iter().map(|(_, fixture)| &*fixture.importer);
        let problem = link_problem(found.link, importers)?;
        let item = found.item.map(FoundItem::name);
        Some(set.failure(document, item, problem))
    });
    example_failures.chain(link_failures).collect()
}

/// The problem with `link`, if any: it is a Frost link without a target, or one of `importers` does not register its target's module.
fn link_problem<'a>(
    link: &Link,
    mut importers: impl Iterator<Item = &'a Importer>,
) -> Option<Problem> {
    let target = match link {
        Link::Url { .. } => return None,
        Link::Frost {
            path,
            disambiguator,
            target,
        } => target.as_ref().ok_or_else(|| Problem::BrokenLink {
            path: path.clone(),
            disambiguator: *disambiguator,
        }),
        Link::Section {
            path,
            section,
            target,
        } => target.as_ref().ok_or_else(|| Problem::BrokenSectionLink {
            path: path.clone(),
            section: section.clone(),
        }),
    };
    let target = match target {
        Ok(target) => target,
        Err(broken) => return Some(broken),
    };
    // The globals and the pages are in no module, and need none registered.
    let module = target.document().module()?;
    let unregistered = importers.any(|importer| !registers(importer, module));
    unregistered.then(|| Problem::LinkToUnregisteredModule {
        link: link.written(),
        module: module.to_string(),
    })
}

/// The failures of the kinds and signatures of `document`'s entries, `items` being those of the globals or of the module it documents.
fn entry_failures(set: &SetWithOrigins, document: &DocumentId, items: &LiveItems) -> Vec<Failure> {
    let name = &set
        .documents
        .get(document)
        .expect("the document is one of the set's")
        .name;
    let binding = EntryBinding::of(document, name);
    set.documents
        .contents(document)
        .entries
        .iter()
        .flat_map(|entry| {
            entry_problems(&binding, entry, items)
                .into_iter()
                .map(|problem| set.failure(document, Some(entry.path), problem))
        })
        .collect()
}

/// What is wrong with `entry`'s kind, which must be its item's, or with its signature, if it has one;
/// `binding` being what its document's examples call its entries through.
fn entry_problems(binding: &EntryBinding, entry: &FoundEntry, items: &LiveItems) -> Vec<Problem> {
    if let Some(actual) = items.kind(entry.path)
        && actual != entry.item_kind
    {
        return vec![Problem::KindMismatch {
            documented: entry.item_kind,
            actual,
        }];
    }
    let Some(signature) = &entry.signature else {
        return Vec::new();
    };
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
    for (position, fixture) in fixtures {
        match run::run(code, expect, fixture) {
            Ok(()) => return None,
            Err(reason) if fixtures.len() == 1 => reasons.push(reason),
            Err(reason) => reasons.push(format!("with importer {position}, {reason}")),
        }
    }
    (!reasons.is_empty()).then_some(reasons)
}
