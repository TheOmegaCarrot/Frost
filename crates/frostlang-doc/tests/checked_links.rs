//! Links in the documents a check is responsible for: each has a target,
//! and that target lies in a module the importers the documents are checked against register.

use std::sync::Arc;

use frostlang::stdlib::StdlibConfig;
use frostlang::{
    DocSetInput, Extension, HostComponent, Importer, ImporterBuilder, MarkdownSource,
    ModuleMarkdown, Stdlib, frost_fn,
};
use frostlang_doc::{
    Disambiguator, DocSet, Document, DocumentId, Location, PageFamily, Problem, ResolvedLink,
    check_extension, check_extension_with_importers, check_host,
};

use crate::geometry::{self, at, failures, located, problems};
use crate::helpers::page;

/// The complete standard library, which every importer here holds unless it says otherwise.
fn complete_stdlib() -> Stdlib {
    Stdlib::complete(StdlibConfig::default())
}

/// The failure a link to `path` with `disambiguator`, at `place`, gives where it has no target.
fn broken(
    place: Location,
    path: &str,
    disambiguator: Option<Disambiguator>,
) -> (Location, Problem) {
    let problem = Problem::BrokenLink {
        path: path.to_string(),
        disambiguator,
    };
    (place, problem)
}

/// The failure `link`, as written, at `place`, gives where it points into `ext.compass` and an importer lacks it.
fn into_unregistered_compass(place: Location, link: &str) -> (Location, Problem) {
    let problem = Problem::LinkToUnregisteredModule {
        link: link.to_string(),
        module: "ext.compass".to_string(),
    };
    (place, problem)
}

// -- Links without a target --

/// The geometry documentation's `pen.ink`, then a section, linking into standard library modules,
/// some by paths a set holding the modules' documentation would find broken.
const INTO_THE_STANDARD_LIBRARY: &str = r"Its ink is as [`std.fs.raed`] reads.

## Links

To [`std.fs`], [`item@std.math.floor`], and [reading](frost:std.fs#reading).
";

#[test]
fn a_link_into_a_standard_library_module_the_input_lacks_fails_where_it_is() {
    let docs = || geometry::docs(INTO_THE_STANDARD_LIBRARY);
    assert!(
        DocSet::build(&DocSetInput::new().with_extension(docs())).is_ok(),
        "building the set admits the links, which have no target"
    );
    // The importer provides each module: what counts is that the set has no documentation of it to point to.
    let importer = ImporterBuilder::new()
        .with_stdlib(complete_stdlib())
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .build();
    let failures = failures(check_extension_with_importers(
        docs(),
        &DocSetInput::new(),
        [importer],
    ));
    assert_eq!(
        problems(&failures),
        [
            broken(at(Some("pen.ink")), "std.fs.raed", None),
            broken(at(None), "std.fs", None),
            broken(at(None), "std.math.floor", Some(Disambiguator::Item)),
            (
                at(None),
                Problem::BrokenSectionLink {
                    path: "std.fs".to_string(),
                    section: "reading".to_string(),
                }
            ),
        ],
        "each link fails in the extension's own documents, at the innermost entry holding it"
    );
}

#[test]
fn check_extension_finds_a_target_for_every_link_into_the_standard_library() {
    // Its input holds the complete standard library's documentation, and its importers the complete standard library.
    let more = r"## Links

To [`std.fs`] and [`std.math`].
";
    assert_eq!(
        check_extension(geometry::docs(more), [geometry::extension(false)]),
        Ok(())
    );
}

// -- Links into modules an importer does not register --

#[frost_fn]
fn north() -> i64 {
    0
}

/// The documentation of `ext.compass`: a section, the function `north`, and the document of a namespace `points`.
fn compass_docs() -> ModuleMarkdown {
    let own = MarkdownSource::new(
        "compass",
        "the compass docs",
        r"# Compass

Directions.

## About

Where the needle points.

## `north`

Up.
",
    );
    let points = MarkdownSource::new(
        "compass.points",
        "the compass docs",
        "# Points\n\nThe points of the compass.\n",
    );
    ModuleMarkdown::new(own).with_namespace(points)
}

/// An input holding the complete standard library's documentation and `ext.compass`'s.
fn compass_input() -> DocSetInput {
    DocSetInput::new()
        .with_stdlib(&complete_stdlib())
        .with_extension(compass_docs())
}

/// An importer with the complete standard library, `ext.geometry`, and `ext.compass` if `with_compass`.
fn importer(with_compass: bool) -> Arc<Importer> {
    let compass = Extension::builder("compass")
        .function(north_frost())
        .build();
    let builder = ImporterBuilder::new()
        .with_stdlib(complete_stdlib())
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension");
    let builder = if with_compass {
        builder
            .with_extension(compass)
            .expect("each extension has its own name")
    } else {
        builder
    };
    builder.build()
}

/// The geometry documentation's `pen.ink`, then a section, linking into `ext.compass` in each way a link may.
const INTO_THE_COMPASS: &str = r"Its ink points [`ext.compass.north`].

## Links

To [`ext.compass`], [`item@ext.compass.north`], [`ext.compass.points`], and [the needle](frost:ext.compass#about).
";

#[test]
fn a_link_into_a_module_an_importer_does_not_register_fails_where_it_is() {
    let failures = failures(check_extension_with_importers(
        geometry::docs(INTO_THE_COMPASS),
        &compass_input(),
        [importer(false)],
    ));
    assert_eq!(
        problems(&failures),
        [
            into_unregistered_compass(at(Some("pen.ink")), "ext.compass.north"),
            into_unregistered_compass(at(None), "ext.compass"),
            into_unregistered_compass(at(None), "item@ext.compass.north"),
            into_unregistered_compass(at(None), "ext.compass.points"),
            into_unregistered_compass(at(None), "ext.compass#about"),
        ],
        "each link names its path as written, and the module it points into, a namespace's document pointing into its module"
    );
}

#[test]
fn a_link_into_a_module_every_importer_registers_passes() {
    let checked = check_extension_with_importers(
        geometry::docs(INTO_THE_COMPASS),
        &compass_input(),
        [importer(true), importer(true)],
    );
    assert_eq!(checked, Ok(()));
}

#[test]
fn a_link_fails_once_whichever_and_however_many_importers_lack_its_module() {
    let more = r"## Links

To [`ext.compass.north`].
";
    // Whether each importer registers `ext.compass`.
    let cases: [&[bool]; 4] = [
        &[false, true],
        &[true, false],
        &[true, false, true],
        &[false, true, false],
    ];
    for registering in cases {
        let importers = registering
            .iter()
            .map(|&with_compass| importer(with_compass));
        let failures = failures(check_extension_with_importers(
            geometry::docs(more),
            &compass_input(),
            importers,
        ));
        assert_eq!(
            problems(&failures),
            [into_unregistered_compass(at(None), "ext.compass.north")],
            "one importer lacking the module is enough, in any position: {registering:?}"
        );
    }
}

#[test]
fn a_link_into_a_standard_library_module_an_importer_does_not_register_fails() {
    // The input documents the complete standard library, and the importer has none of it.
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .build();
    let more = r"## Links

To [`std.math.floor`].
";
    let failures = failures(check_extension_with_importers(
        geometry::docs(more),
        &DocSetInput::new().with_stdlib(&complete_stdlib()),
        [importer],
    ));
    assert_eq!(
        problems(&failures),
        [(
            at(None),
            Problem::LinkToUnregisteredModule {
                link: "std.math.floor".to_string(),
                module: "std.math".to_string(),
            }
        )],
        "a standard library module must be registered as any other"
    );
}

#[test]
fn the_links_of_a_namespace_s_document_are_checked() {
    let pen = MarkdownSource::new(
        "geometry.pen",
        geometry::ORIGIN,
        "# Pens\n\nInk is read by [`std.fs`] and points [`ext.compass.north`].\n",
    );
    // The input lacks the standard library's documentation, and the importer lacks `ext.compass`.
    let failures = failures(check_extension_with_importers(
        geometry::docs("").with_namespace(pen),
        &DocSetInput::new().with_extension(compass_docs()),
        [importer(false)],
    ));
    let in_pen = || Location {
        document: DocumentId::Namespace {
            module: "ext.geometry".to_string(),
            namespace: "pen".to_string(),
        },
        item: None,
    };
    assert_eq!(
        problems(&failures),
        [
            broken(in_pen(), "std.fs", None),
            into_unregistered_compass(in_pen(), "ext.compass.north"),
        ],
        "a namespace's document is one of its module's, so its links are checked too"
    );
}

#[test]
fn an_importer_without_the_documented_module_checks_none_of_its_links() {
    // The second importer has neither the extension nor `ext.compass`.
    let bare = ImporterBuilder::new()
        .with_stdlib(complete_stdlib())
        .build();
    let more = r"## Links

To [`ext.compass.north`] and [`double`].
";
    let failures = failures(check_extension_with_importers(
        geometry::docs(more),
        &compass_input(),
        [importer(true), bare],
    ));
    assert_eq!(
        problems(&failures),
        [(at(None), Problem::Unregistered { importer: 2 })],
        "the documents are checked against the importers holding the module, so neither link fails"
    );
}

#[test]
fn links_to_the_globals_and_the_pages_need_no_module() {
    // The importer has the extension alone, without even the standard library.
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .build();
    let more = r"## Links

To [`map`], [`global@filter`], [`lang.overview`], and [`intro.welcome`].
";
    let checked =
        check_extension_with_importers(geometry::docs(more), &DocSetInput::new(), [importer]);
    assert_eq!(checked, Ok(()));
}

// -- The host's documents --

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

/// The documentation of `game`: its `score`, holding `more`.
fn game_docs(more: &str) -> ModuleMarkdown {
    let markdown = format!(
        r"# Game

The host's game.

## `score`

The score so far. {more}

```frost signature
game.score()
```
"
    );
    ModuleMarkdown::new(MarkdownSource::new("game", "the game docs", markdown))
}

/// A host page named `running`, holding `text` after its title.
fn running_page(text: &str) -> MarkdownSource {
    MarkdownSource::new(
        "running",
        "the host's pages",
        format!("# Running\n\n{text}\n"),
    )
}

/// The host's page `running`, as a failure's location.
fn on_running() -> Location {
    Location {
        document: page(PageFamily::Host, "running"),
        item: None,
    }
}

/// The location of `game`'s entry `score`.
fn at_score() -> Location {
    Location {
        document: DocumentId::Module {
            path: "game".to_string(),
        },
        item: Some("score".to_string()),
    }
}

/// An importer with the complete standard library and `game`.
fn game_importer() -> Arc<Importer> {
    ImporterBuilder::new()
        .with_stdlib(complete_stdlib())
        .with_component(game())
        .expect("an empty importer accepts any component")
        .build()
}

/// Whether `content` holds a Frost link without a target.
fn has_link_without_target(content: &Document<ResolvedLink>) -> bool {
    let mut found = false;
    // Mapping visits every link; the mapped document itself is not wanted.
    content.clone().map_links(|link| {
        found |= matches!(
            link,
            ResolvedLink::Frost { target: None, .. } | ResolvedLink::Section { target: None, .. }
        );
    });
    found
}

#[test]
fn check_host_fails_a_link_in_the_host_s_documents_into_a_standard_library_module_the_input_lacks()
{
    let input = || {
        DocSetInput::new()
            .with_component(game_docs("It is kept as [`std.math.floor`] rounds."))
            .with_host_pages([running_page("Scripts may round with [`std.math`].")])
    };
    // The importer installs `std.math`, but the input has no documentation of it to point to.
    let found = located(&failures(check_host(&input(), &game_importer())));
    assert_eq!(
        found,
        [
            broken(on_running(), "std.math", None),
            broken(at_score(), "std.math.floor", None),
        ],
        "the host's page and its component's documentation each fail"
    );
    assert_eq!(
        check_host(&input().with_stdlib(&complete_stdlib()), &game_importer()),
        Ok(()),
        "adding the standard library's documentation gives each link its target"
    );
}

#[test]
fn check_host_fails_a_link_in_the_host_s_documents_into_a_module_the_importer_does_not_register() {
    let input = DocSetInput::new()
        .with_extension(geometry::docs(""))
        .with_component(game_docs("It doubles as [`ext.geometry.double`] does."))
        .with_host_pages([running_page("See [`ext.geometry`].")]);
    let found = located(&failures(check_host(&input, &game_importer())));
    let into_geometry = |place: Location, link: &str| {
        let problem = Problem::LinkToUnregisteredModule {
            link: link.to_string(),
            module: "ext.geometry".to_string(),
        };
        (place, problem)
    };
    assert_eq!(
        found,
        [
            into_geometry(on_running(), "ext.geometry"),
            (
                Location {
                    document: DocumentId::Module {
                        path: "ext.geometry".to_string(),
                    },
                    item: None,
                },
                Problem::Unregistered { importer: 1 }
            ),
            into_geometry(at_score(), "ext.geometry.double"),
        ],
        "the extension is documented but not installed, so each link into it fails too"
    );
}

#[test]
fn check_host_checks_the_links_of_no_documents_but_the_host_s() {
    // The extension's documentation links into a standard library module the input lacks, as the core's pages do.
    let input = DocSetInput::new()
        .with_extension(geometry::docs(INTO_THE_STANDARD_LIBRARY))
        .with_host_pages([running_page("Scripts run.")]);
    let set = DocSet::build(&input).expect("the set builds");
    let is_core_page = |document: &DocumentId| matches!(document, DocumentId::Page { family, .. } if *family != PageFamily::Host);
    assert!(
        set.documents()
            .any(|(document, content)| is_core_page(&document) && has_link_without_target(content)),
        "a core page must hold a link without a target, or passing the check below proves nothing"
    );
    let geometry = set
        .document(&DocumentId::Module {
            path: "ext.geometry".to_string(),
        })
        .expect("the extension's document is the set's");
    assert!(
        has_link_without_target(geometry),
        "the extension's document must hold a link without a target, or passing the check below proves nothing"
    );
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .build();
    assert_eq!(
        check_host(&input, &importer),
        Ok(()),
        "only the host's pages and components are checked"
    );
}
