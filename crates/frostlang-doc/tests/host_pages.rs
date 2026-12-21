//! A host's own pages: their family, the rules for their names, links to them, checking them with `check_host`,
//! and their Frost form.

use std::sync::Arc;

use frostlang::stdlib::StdlibConfig;
use frostlang::{
    DocSetInput, HostComponent, Importer, ImporterBuilder, MarkdownSource, ModuleMarkdown, Stdlib,
    Value, frost_fn, to_value,
};
use frostlang_doc::mdbook::render;
use frostlang_doc::{
    DocSet, DocumentId, Location, PageFamily, Problem, Resolution, Target, check_extension,
    check_host,
};

use crate::frost_form::run_with_doc;
use crate::geometry::{self, failures};
use crate::helpers::page;

/// Where the host pages' Markdown comes from, as failures name it.
const PAGES_ORIGIN: &str = "the host's pages";

/// A host page named `name`, holding `markdown`.
fn host_page(name: &str, markdown: &str) -> MarkdownSource {
    MarkdownSource::new(name.to_string(), PAGES_ORIGIN, markdown.to_string())
}

/// A host page named `name`, titled `title`, with a summary and nothing else.
fn titled_page(name: &str, title: &str) -> MarkdownSource {
    host_page(name, &format!("# {title}\n\nAbout {title}.\n"))
}

/// The identity of the host's page named `name`.
fn host(name: &str) -> DocumentId {
    page(PageFamily::Host, name)
}

/// The host's page named `name`, as a link's target.
fn host_target(name: &str) -> Target {
    Target::Document {
        document: host(name),
    }
}

/// The section named `name` of the host's page named `page_name`, as a link's target.
fn host_section(page_name: &str, name: &str) -> Target {
    Target::Section {
        document: host(page_name),
        name: name.to_string(),
    }
}

#[frost_fn]
fn score() -> i64 {
    7
}

/// The host component `game`.
fn game() -> HostComponent {
    HostComponent::builder("game")
        .function(score_frost())
        .build()
}

/// Documentation of the host component `game`, holding `markdown`.
fn game_docs(markdown: &str) -> ModuleMarkdown {
    ModuleMarkdown::new(MarkdownSource::new(
        "game",
        "the game docs",
        markdown.to_string(),
    ))
}

/// Documentation of `game` linking to the host's page `running`.
const GAME_DOCS: &str = r"# Game

The host's game, run as [the host's page](frost:host.running) tells.

## `score`

The score so far.

```frost signature
game.score()
```
";

/// An importer with the contained standard library and each of `components`.
fn importer_with(components: impl IntoIterator<Item = HostComponent>) -> Arc<Importer> {
    components
        .into_iter()
        .fold(
            ImporterBuilder::new().with_stdlib(Stdlib::contained(StdlibConfig::default())),
            |importer, component| {
                importer
                    .with_component(component)
                    .expect("each component has its own name")
            },
        )
        .build()
}

/// The host's pages of the examples here: `running`, a page under it, and `game`.
fn pages() -> Vec<MarkdownSource> {
    vec![
        host_page(
            "running",
            r"# Running scripts

How scripts run.

## Starting

Scripts start.
",
        ),
        titled_page("running.arguments", "Arguments"),
        titled_page("game", "The game"),
    ]
}

/// An input documenting `game` by [`GAME_DOCS`], with `pages` as the host's pages.
fn game_input(pages: impl IntoIterator<Item = MarkdownSource>) -> DocSetInput {
    DocSetInput::new()
        .with_component(game_docs(GAME_DOCS))
        .with_host_pages(pages)
}

/// The set built from `input`, which must build.
fn build(input: &DocSetInput) -> DocSet {
    DocSet::build(input).unwrap_or_else(|error| panic!("the set builds: {error}"))
}

/// The location and problem of each of `failures`.
fn located(failures: &[frostlang_doc::Failure]) -> Vec<(Location, Problem)> {
    failures
        .iter()
        .map(|failure| (failure.location.clone(), failure.problem.clone()))
        .collect()
}

/// The place that is the whole of the host's page named `name`.
fn on_page(name: &str) -> Location {
    Location {
        document: host(name),
        item: None,
    }
}

/// The failures of building a set with `pages` as the host's, which must fail.
fn build_failures(pages: impl IntoIterator<Item = MarkdownSource>) -> Vec<(Location, Problem)> {
    let input = DocSetInput::new().with_host_pages(pages);
    located(&failures(DocSet::build(&input)))
}

/// The failures of checking `pages` alone as the host's against an importer with no components, which must fail.
fn check_host_failures(
    pages: impl IntoIterator<Item = MarkdownSource>,
) -> Vec<(Location, Problem)> {
    let input = DocSetInput::new().with_host_pages(pages);
    located(&failures(check_host(&input, &importer_with([]))))
}

// -- Families --

#[test]
fn the_families_are_in_reading_order_with_their_prefixes() {
    let prefixes: Vec<&str> = PageFamily::ALL
        .into_iter()
        .map(PageFamily::prefix)
        .collect();
    assert_eq!(
        prefixes,
        ["intro", "lang", "host"],
        "the introduction, then the reference, then the host's pages"
    );
    assert!(
        PageFamily::ALL.is_sorted(),
        "the families' order is their reading order"
    );
    assert!(
        host("a") > page(PageFamily::Language, "z"),
        "pages order by family first, as reading order has them"
    );
}

#[test]
fn a_set_holds_the_host_s_pages_after_the_core_s_in_the_order_given() {
    let set = build(&game_input(pages()));
    let names: Vec<&str> = set
        .host_pages()
        .iter()
        .map(|page| page.name.as_str())
        .collect();
    assert_eq!(names, ["running", "running.arguments", "game"]);

    let documents: Vec<DocumentId> = set.documents().map(|(document, _)| document).collect();
    let families: Vec<Option<PageFamily>> = documents
        .iter()
        .map(|document| match document {
            DocumentId::Page { family, .. } => Some(*family),
            _ => None,
        })
        .collect();
    let host_pages: Vec<&DocumentId> = documents
        .iter()
        .filter(|document| {
            matches!(
                document,
                DocumentId::Page {
                    family: PageFamily::Host,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(
        host_pages,
        [&host("running"), &host("running.arguments"), &host("game")],
        "the host's pages, in the order given"
    );
    let last_core_page = families
        .iter()
        .rposition(|family| {
            matches!(
                family,
                Some(PageFamily::Introduction | PageFamily::Language)
            )
        })
        .expect("the set holds the core's pages");
    let first_host_page = families
        .iter()
        .position(|family| *family == Some(PageFamily::Host))
        .expect("the set holds the host's pages");
    let first_module = documents
        .iter()
        .position(|document| document.module().is_some())
        .expect("the set holds a module");
    assert!(
        last_core_page < first_host_page && first_host_page < first_module,
        "the host's pages follow the core's and precede the modules: {documents:?}"
    );

    let running = set
        .document(&host("running"))
        .expect("the page is the set's");
    assert_eq!(running.title, "Running scripts");
}

#[test]
fn a_set_without_host_pages_has_none() {
    let set = build(&DocSetInput::new());
    assert!(set.host_pages().is_empty());
    assert_eq!(set.lookup("host.running"), Resolution::Broken);
    let with_stdlib =
        build(&DocSetInput::new().with_stdlib(&Stdlib::complete(StdlibConfig::default())));
    assert!(
        with_stdlib.host_pages().is_empty(),
        "documenting the standard library adds no host pages"
    );
}

// -- Reading --

#[test]
fn an_unreadable_host_page_fails_where_it_is() {
    let failures = build_failures([host_page("running", "No title.\n")]);
    let [(location, Problem::Unreadable(_))] = failures.as_slice() else {
        panic!("one failure to read, not {failures:?}");
    };
    assert_eq!(*location, on_page("running"));
}

#[test]
fn a_host_page_documents_no_entries() {
    let markdown = r"# Running

How scripts run.

## `run`

An entry.
";
    let failures = build_failures([host_page("running", markdown)]);
    assert!(
        matches!(failures.as_slice(), [(_, Problem::Unreadable(error))] if error.to_string().contains("a page documents no entries")),
        "{failures:?}"
    );
}

// -- Names --

#[test]
fn host_pages_named_by_the_rules_build() {
    // A keyword is a fine segment: a page's name is only a path and a file name.
    let names = [
        "a",
        "a.x",
        "a.x.deep",
        "a.y",
        "match",
        "match.if",
        "snake_case2",
    ];
    let pages = names.iter().map(|name| titled_page(name, name));
    let set = build(&DocSetInput::new().with_host_pages(pages));
    let read: Vec<&str> = set
        .host_pages()
        .iter()
        .map(|page| page.name.as_str())
        .collect();
    assert_eq!(read, names);
}

#[test]
fn a_host_page_not_named_by_identifier_like_segments_fails() {
    for name in ["", "two words", "a..b", ".a", "a.", "1st", "a-b", "a.1"] {
        let failures = build_failures([titled_page("top", "Top"), titled_page(name, "Page")]);
        let misnamed: Vec<&Location> = failures
            .iter()
            .filter(|(_, problem)| *problem == Problem::MisnamedPage)
            .map(|(location, _)| location)
            .collect();
        assert_eq!(
            misnamed,
            [&on_page(name)],
            "{name:?} is misnamed: {failures:?}"
        );
    }
}

#[test]
fn two_host_pages_of_one_name_fail() {
    let failures = build_failures([
        titled_page("running", "First"),
        titled_page("game", "Game"),
        titled_page("running", "Second"),
    ]);
    assert_eq!(failures, [(on_page("running"), Problem::DuplicatePage)]);
}

#[test]
fn a_host_page_under_another_follows_it_or_a_page_under_it() {
    // The failures of building a set with the host pages named `names`, in order.
    let failures_of = |names: &[&str]| {
        let pages = names.iter().map(|name| titled_page(name, name));
        match DocSet::build(&DocSetInput::new().with_host_pages(pages)) {
            Ok(_) => Vec::new(),
            Err(error) => located(error.failures()),
        }
    };
    let misplaced = |name: &str, parent: &str| {
        let problem = Problem::MisplacedPage {
            parent: parent.to_string(),
        };
        vec![(on_page(name), problem)]
    };
    assert_eq!(
        failures_of(&["a", "b", "a.x"]),
        misplaced("a.x", "a"),
        "interleaved: `b` comes between `a` and the page under it"
    );
    assert_eq!(
        failures_of(&["a", "a.x", "b", "a.y"]),
        misplaced("a.y", "a"),
        "interleaved after a sibling: `b` comes between two pages under `a`"
    );
    assert_eq!(
        failures_of(&["a.x", "a"]),
        misplaced("a.x", "a"),
        "a page under another comes after it"
    );
    assert_eq!(
        failures_of(&["a", "a.x.y"]),
        misplaced("a.x.y", "a.x"),
        "a page under a page that is missing"
    );
    assert_eq!(
        failures_of(&["a", "a.x", "a.x.y", "a.y", "a.y.z", "b"]),
        Vec::new(),
        "each page follows its parent or another page under its parent"
    );
}

#[test]
fn a_page_name_failure_names_the_rule() {
    let cases = [
        (
            Problem::MisnamedPage,
            "a page's name is `.`-separated segments, each identifier-like",
        ),
        (
            Problem::DuplicatePage,
            "another page of its family has this name",
        ),
        (
            Problem::MisplacedPage {
                parent: "types".to_string(),
            },
            "a page under `types` comes just after `types` or another page under it",
        ),
    ];
    for (problem, fragment) in cases {
        assert!(
            problem.to_string().contains(fragment),
            "{problem:?} reads {problem}"
        );
    }
}

// -- Resolution --

#[test]
fn links_resolve_to_the_host_s_pages_and_their_sections() {
    let set = build(&game_input(pages()));
    let game_document = DocumentId::Module {
        path: "game".to_string(),
    };
    let cases = [
        ("host.running", host_target("running")),
        ("host.running.arguments", host_target("running.arguments")),
        ("host.game", host_target("game")),
        ("host.running#starting", host_section("running", "starting")),
        (
            "game",
            Target::Document {
                document: game_document.clone(),
            },
        ),
    ];
    for from in [
        game_document,
        host("game"),
        page(PageFamily::Language, "overview"),
    ] {
        for (path, target) in &cases {
            assert_eq!(
                set.resolve(&from, path),
                Resolution::Found(target.clone()),
                "`{path}` from {from}"
            );
        }
    }
    for (path, target) in cases {
        assert_eq!(
            set.lookup(path),
            Resolution::Found(target),
            "`{path}` looked up"
        );
    }
    assert_eq!(
        set.resolve_section_link(&host("game"), "host.running", "starting"),
        Resolution::Found(host_section("running", "starting"))
    );
}

#[test]
fn links_to_what_the_host_s_pages_lack_are_broken() {
    let set = build(&game_input(pages()));
    for path in [
        "host.missing",
        "host",
        "host.running.missing",
        "host.running#missing",
        "host.missing#starting",
        "running",
        "lang.running",
    ] {
        assert_eq!(
            set.resolve(&host("game"), path),
            Resolution::Broken,
            "`{path}` names nothing"
        );
    }
}

#[test]
fn a_link_from_a_host_page_resolves_only_absolutely() {
    let pages = vec![host_page(
        "running",
        r"# Running

To [`score`].
",
    )];
    let failures = located(&failures(DocSet::build(&game_input(pages))));
    assert_eq!(
        failures,
        [(
            on_page("running"),
            Problem::BrokenLink {
                path: "score".to_string(),
                disambiguator: None,
            }
        )],
        "`score` is relative to no module from a page"
    );
}

#[test]
fn a_host_page_named_after_a_core_page_is_its_own_page() {
    let core = DocSetInput::new();
    let name = core.language()[0].name();
    let set = build(&DocSetInput::new().with_host_pages([titled_page(name, "The program")]));
    let host_resolution = set.lookup(&format!("host.{name}"));
    let language_resolution = set.lookup(&format!("lang.{name}"));
    assert_eq!(
        host_resolution,
        Resolution::Found(host_target(name)),
        "`host.{name}` is the host's page"
    );
    assert_eq!(
        language_resolution,
        Resolution::Found(Target::Document {
            document: page(PageFamily::Language, name)
        }),
        "`lang.{name}` is the core's page"
    );
    assert_ne!(host_resolution, language_resolution);

    let book = render(&set, "Names", "program");
    let path = name.replace('.', "/");
    for written in [
        format!("src/program/{path}.md"),
        format!("src/lang/{path}.md"),
    ] {
        assert!(
            book.files().any(|(file, _)| file == written),
            "the book writes {written}"
        );
    }
}

// -- check_host --

#[test]
fn a_host_s_pages_and_components_pass_together() {
    let importer = importer_with([game()]);
    assert_eq!(check_host(&game_input(pages()), &importer), Ok(()));
    // Alone, the component's link to the host's page resolves to nothing.
    let alone = failures(check_host(&game_input([]), &importer));
    assert!(
        matches!(&alone[..], [failure] if matches!(&failure.problem, Problem::BrokenLink { path, .. } if path == "host.running")),
        "{alone:?}"
    );
}

#[test]
fn a_host_page_s_examples_run_against_the_importer_with_nothing_bound() {
    let markdown = r#"# Running

How scripts run.

```frost
import('game').score()
#= {result: 7}
```

```frost illustrative
args @ map(fn argument -> argument)
```

## Starting

Scripts start.
"#;
    let importer = importer_with([game()]);
    let mut with_examples = pages();
    with_examples[0] = host_page("running", markdown);
    assert_eq!(
        check_host(&game_input(with_examples.clone()), &importer),
        Ok(())
    );

    // Nothing is bound: `game` is reached only by importing it.
    let unbound = r"# Running

How scripts run.

```frost
game.score()
#= {result: 7}
```

## Starting

Scripts start.
";
    with_examples[0] = host_page("running", unbound);
    let found = located(&failures(check_host(&game_input(with_examples), &importer)));
    assert!(
        matches!(found.as_slice(), [(location, Problem::FailedExample { ordinal: 1, .. })] if *location == on_page("running")),
        "{found:?}"
    );
}

#[test]
fn check_host_reports_each_failing_example_of_a_host_page() {
    let markdown = r"# Running

How scripts run.

```frost
1 + 1
#= {result: 3}
```

```frost illustrative
def = 1
```
";
    let found = check_host_failures([host_page("running", markdown)]);
    let problems: Vec<&Problem> = found.iter().map(|(_, problem)| problem).collect();
    assert!(
        found
            .iter()
            .all(|(location, _)| *location == on_page("running")),
        "each failure is on the page: {found:?}"
    );
    assert!(
        matches!(
            problems.as_slice(),
            [
                Problem::FailedExample { ordinal: 1, .. },
                Problem::Unparsable { ordinal: 2, .. },
            ]
        ),
        "a failing tested example and an unparsable illustrative one: {found:?}"
    );
}

#[test]
fn check_host_reports_each_broken_link_of_a_host_page_and_then_runs_no_example() {
    let markdown = r"# Running

To [`host.missing`] and [the start](frost:host.running#missing).

```frost
1 + 1
#= {result: 3}
```
";
    let found = check_host_failures([host_page("running", markdown)]);
    let problems: Vec<&Problem> = found.iter().map(|(_, problem)| problem).collect();
    assert!(
        found
            .iter()
            .all(|(location, _)| *location == on_page("running")),
        "each failure is on the page: {found:?}"
    );
    assert!(
        matches!(
            problems.as_slice(),
            [
                Problem::BrokenLink { path, .. },
                Problem::UnknownSection { section, .. },
            ] if path == "host.missing" && section == "missing"
        ),
        "the links fail building the set, so the failing example is not run: {found:?}"
    );
}

#[test]
fn check_host_fails_on_a_host_page_it_cannot_read_or_that_is_misnamed() {
    let unreadable = check_host_failures([host_page("running", "No title.\n")]);
    assert!(
        matches!(unreadable.as_slice(), [(location, Problem::Unreadable(_))] if *location == on_page("running")),
        "{unreadable:?}"
    );
    let misnamed = check_host_failures([titled_page("running.arguments", "Arguments")]);
    assert_eq!(
        misnamed,
        [(
            on_page("running.arguments"),
            Problem::MisplacedPage {
                parent: "running".to_string()
            }
        )]
    );
}

#[test]
fn check_host_checks_each_host_component_s_documentation_as_a_module() {
    let importer = importer_with([game()]);
    // The failures of checking documentation of `game` holding `markdown`, beside the host's pages.
    let failures_of = |markdown: &str| {
        let input = DocSetInput::new()
            .with_component(game_docs(markdown))
            .with_host_pages(pages());
        located(&failures(check_host(&input, &importer)))
    };
    let at_game = Location {
        document: DocumentId::Module {
            path: "game".to_string(),
        },
        item: None,
    };

    // `score` has no entry.
    let undocumented = r"# Game

The host's game, run as [the host's page](frost:host.running) tells.
";
    assert_eq!(
        failures_of(undocumented),
        [(
            at_game.clone(),
            Problem::Undocumented {
                item: "score".to_string()
            }
        )]
    );

    // The link to `host.missing` resolves to nothing, which fails building the set, so coverage is not checked.
    let broken = r"# Game

The host's game, as [`host.missing`] tells.
";
    assert_eq!(
        failures_of(broken),
        [(
            at_game,
            Problem::BrokenLink {
                path: "host.missing".to_string(),
                disambiguator: None,
            }
        )],
        "only the failure to build"
    );
}

#[test]
fn check_host_runs_a_component_s_examples_with_it_bound() {
    let markdown = r"# Game

The host's game.

## `score`

The score so far.

```frost signature
game.score()
```

```frost
game.score()
#= {result: 7}
```
";
    let input = DocSetInput::new().with_component(game_docs(markdown));
    assert_eq!(check_host(&input, &importer_with([game()])), Ok(()));
}

#[test]
fn check_host_fails_when_a_module_s_documentation_cannot_be_read() {
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .build();
    let unreadable = ModuleMarkdown::new(MarkdownSource::new("geometry", "broken", "No title.\n"));
    let input = DocSetInput::new()
        .with_extension(unreadable)
        .with_host_pages(pages());
    let failures = failures(check_host(&input, &importer));
    assert!(
        matches!(failures.as_slice(), [failure] if matches!(failure.problem, Problem::Unreadable(_))
            && failure.location.document == DocumentId::Module { path: "ext.geometry".to_string() }),
        "{failures:?}"
    );
}

#[test]
fn check_host_leaves_an_extension_s_own_documentation_to_its_own_check() {
    // The geometry documentation leaves the extension's function `extra` undocumented.
    let extension_docs = geometry::docs("");
    assert!(
        check_extension(extension_docs.clone(), [geometry::extension(true)]).is_err(),
        "the extension's documentation fails its own check"
    );
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(true))
        .expect("an empty importer accepts any extension")
        .build();
    let input = DocSetInput::new()
        .with_extension(extension_docs)
        .with_host_pages(pages());
    assert_eq!(
        check_host(&input, &importer),
        Ok(()),
        "only the host's components and pages are checked, not an extension's modules"
    );
}

#[test]
fn check_host_resolves_links_among_the_input_s_modules() {
    let pages = vec![host_page(
        "running",
        r"# Running

With [`ext.geometry.double`], [`std.math`], [`game.score`], and [`map`].
",
    )];
    let contained = || Stdlib::contained(StdlibConfig::default());
    let input = game_input(pages)
        .with_stdlib(&contained())
        .with_extension(geometry::docs(""));
    let importer = ImporterBuilder::new()
        .with_stdlib(contained())
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .with_component(game())
        .expect("the component's name is free")
        .build();
    assert_eq!(check_host(&input, &importer), Ok(()));
    // A link into a module the input lacks would pass too, as unavailable: each of these finds its target.
    let set = build(&input);
    for path in ["ext.geometry.double", "std.math", "game.score", "map"] {
        assert!(
            matches!(set.resolve(&host("running"), path), Resolution::Found(_)),
            "`{path}` resolves from the page, not {:?}",
            set.resolve(&host("running"), path)
        );
    }
}

#[test]
fn check_host_fails_for_each_documented_module_the_importer_does_not_register() {
    // The importer has `game` but not the documented extension `ext.geometry`.
    let input = game_input(pages()).with_extension(geometry::docs(""));
    let found = located(&failures(check_host(&input, &importer_with([game()]))));
    assert_eq!(
        found,
        [(
            Location {
                document: DocumentId::Module {
                    path: "ext.geometry".to_string(),
                },
                item: None,
            },
            Problem::Unregistered { importer: 1 }
        )],
        "the extension is documented but not installed"
    );
}

#[test]
fn check_host_checks_no_more_of_a_component_it_does_not_install() {
    // Checked as a module, the component's entries would name nothing and its examples fail.
    let found = located(&failures(check_host(
        &game_input(pages()),
        &importer_with([]),
    )));
    assert_eq!(
        found,
        [(
            Location {
                document: DocumentId::Module {
                    path: "game".to_string(),
                },
                item: None,
            },
            Problem::Unregistered { importer: 1 }
        )],
        "the component is documented but not installed, and nothing else is reported of it"
    );
}

// -- Frost form --

#[test]
fn a_host_page_s_identity_takes_its_frost_form() {
    let value = to_value(&host("running.arguments")).expect("the identity serializes");
    // No `path` key: the path is the family, a `.`, and the name.
    let source = r"
        match doc {
            {kind: 'page', family: 'host', name: 'running.arguments'} if: keys(doc) == ['family', 'kind', 'name'] => 'matched',
            _ => doc,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "a page's identity is its kind, its family's prefix, and its name, but was {}",
        result.to_pretty_string()
    );
    for family in PageFamily::ALL {
        assert_eq!(
            to_value(&family).expect("the family serializes"),
            Value::from(family.prefix()),
            "{family:?} takes the form of its prefix"
        );
    }
}

#[test]
fn a_set_s_frost_form_holds_the_host_s_pages_in_its_documents_and_index() {
    let set = build(&game_input(pages()));
    let value = to_value(&set).expect("the set serializes");
    let source = r"
        def running = {kind: 'page', family: 'host', name: 'running'}
        def is_host_page = fn document -> match document {
            {kind: 'page', family: 'host'} => true,
            _ => false,
        }
        def documents = doc.documents @ filter(fn entry -> is_host_page(entry.document))
        def index = doc.index @ filter(fn record -> is_host_page(record.target.document))
        def references = doc.references @ filter(fn reference -> reference.target.document == running)
        match [documents, index, references] {
            [
                [
                    {document: (running), content: {name: 'running', title: 'Running scripts'}},
                    {document: {name: 'running.arguments'}},
                    {document: {name: 'game'}},
                ],
                [
                    {target: {kind: 'document', document: (running)}, item_kind: null},
                    {target: {kind: 'document', document: {name: 'running.arguments'}}},
                    {target: {kind: 'document', document: {name: 'game'}}},
                ],
                [{target: {kind: 'document', document: (running)}, referenced_by: [{kind: 'document', document: {kind: 'module', path: 'game'}}]}],
            ] => 'matched',
            parts => parts,
        }
    ";
    let result = run_with_doc(source, value);
    assert_eq!(
        result,
        Value::from("matched"),
        "the host's pages are documents and records of the set's Frost form, but was {}",
        result.to_pretty_string()
    );
}
