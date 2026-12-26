//! Rendering a `DocSet` as the source of a book, against a golden copy, and building it with mdbook.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use frostlang::stdlib::StdlibConfig;
use frostlang::{
    DocSetInput, Extension, HostComponent, ImporterBuilder, MarkdownSource, ModuleMarkdown, Stdlib,
    frost_fn,
};
use frostlang_doc::mdbook::{Book, render};
use frostlang_doc::{
    DocSet, DocumentId, PageFamily, Target, check_extension, check_extension_with_importers,
    check_host,
};

use crate::geometry;
use crate::helpers::{links_section, pages_of, section_names};

/// The environment variable that, when set, rewrites the golden book from the fixture instead of comparing with it.
const BLESS: &str = "FROSTDOC_BLESS";

/// The golden copy of the fixture's book, less what the core's own documentation decides (see [`is_core_page`]).
fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mdbook/book")
}

/// Documentation read from `tests/fixtures/mdbook/input/<name>.md`, named `name`.
macro_rules! input {
    ($name:literal) => {
        MarkdownSource::new(
            $name,
            concat!("tests/fixtures/mdbook/input/", $name, ".md"),
            include_str!(concat!("fixtures/mdbook/input/", $name, ".md")),
        )
    };
}

#[frost_fn]
fn measure() -> i64 {
    0
}

#[frost_fn]
fn find() -> i64 {
    0
}

#[frost_fn]
fn score() -> i64 {
    0
}

/// `ext.survey`, with the namespaces `land` and `land.plots`, and `maps` only `with_maps`.
/// It requires `ext.geometry`, so its documentation may link into that extension's.
fn survey(with_maps: bool) -> Extension {
    Extension::builder("survey")
        .function(measure_frost())
        .module("land", |land| {
            land.function(measure_frost())
                .module("plots", |plots| plots.function(measure_frost()))
        })
        .with_if(with_maps, |survey| {
            survey.module("maps", |maps| maps.function(find_frost()))
        })
        .build()
}

fn geometry_docs() -> ModuleMarkdown {
    ModuleMarkdown::new(input!("geometry")).with_namespace(input!("geometry.units"))
}

fn survey_docs() -> ModuleMarkdown {
    ModuleMarkdown::new(input!("survey"))
        .with_namespace(input!("survey.land"))
        .with_namespace(input!("survey.land.plots"))
        .with_namespace(input!("survey.maps"))
}

/// The host component `game`.
fn game() -> HostComponent {
    HostComponent::builder("game")
        .function(score_frost())
        .build()
}

fn game_docs() -> ModuleMarkdown {
    ModuleMarkdown::new(input!("game"))
}

/// The core's documentation with the complete standard library's.
fn stdlib_input() -> DocSetInput {
    DocSetInput::new().with_stdlib(&Stdlib::complete(StdlibConfig::default()))
}

/// The set of the core and the complete standard library, with the extension documented by `docs`.
fn set_with_extension(docs: ModuleMarkdown) -> DocSet {
    DocSet::build(&stdlib_input().with_extension(docs)).expect("the set builds")
}

/// The host's own page read from `tests/fixtures/mdbook/input/program/<name>.md`, named `name`.
macro_rules! host_page {
    ($name:literal) => {
        MarkdownSource::new(
            $name,
            concat!("tests/fixtures/mdbook/input/program/", $name, ".md"),
            include_str!(concat!("fixtures/mdbook/input/program/", $name, ".md")),
        )
    };
}

/// The fixture's own pages, the program's: one with a page under it, and one named like the host component `game`.
fn host_pages() -> Vec<MarkdownSource> {
    vec![
        host_page!("running"),
        host_page!("running.arguments"),
        host_page!("game"),
    ]
}

/// The name of the program the fixture's own pages are about, heading their part of the book.
const PROGRAM: &str = "fixture";

/// What the fixture's book is built from: `ext.geometry`, `ext.survey`, and the host component `game`, each documented, and the host's pages.
fn fixture_input() -> DocSetInput {
    DocSetInput::new()
        .with_extension(geometry_docs())
        .with_extension(survey_docs())
        .with_component(game_docs())
        .with_host_pages(host_pages())
}

/// The fixture's set.
fn fixture_set() -> DocSet {
    DocSet::build(&fixture_input())
        .expect("the fixture's documentation builds, its links resolving")
}

/// The fixture's book.
fn fixture_book() -> Book {
    render(&fixture_set(), PROGRAM)
}

/// The book's file at `path`.
fn file<'a>(book: &'a Book, path: &str) -> &'a str {
    book.files()
        .find(|(file, _)| *file == path)
        .map_or_else(|| panic!("the book has {path}"), |(_, text)| text)
}

/// Whether the book's file at `path` is a page of the core's own documentation.
/// The golden copy leaves these out, and the core's entries in the table of contents,
/// so that it need not change with the core's documentation.
fn is_core_page(path: &str) -> bool {
    path == "globals.md" || path.starts_with("intro/") || path.starts_with("lang/")
}

/// The book's file at `path`, as the golden copy holds it: without the table of contents' entries for the core's pages.
fn as_golden(path: &str, text: &str) -> Option<String> {
    if let Some(page) = path.strip_prefix("src/")
        && is_core_page(page)
    {
        return None;
    }
    if path != "src/SUMMARY.md" {
        return Some(text.to_string());
    }
    let summary = text
        .split_inclusive('\n')
        .filter(|line| {
            // An entry reads `- [Title](path)`.
            let target = line
                .trim_end()
                .strip_suffix(')')
                .and_then(|entry| entry.rsplit_once("]("))
                .map(|(_, target)| target);
            !target.is_some_and(is_core_page)
        })
        .collect();
    Some(summary)
}

/// Every file under `root`, by its path within it, with `/` between components.
fn read_tree(root: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let entries = std::fs::read_dir(&directory)
            .unwrap_or_else(|error| panic!("{} is readable: {error}", directory.display()));
        for entry in entries {
            let path = entry.expect("the directory's entries are readable").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .expect("the file is under the root")
                    .components()
                    .map(|component| component.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                let text = std::fs::read_to_string(&path)
                    .unwrap_or_else(|error| panic!("{} is readable: {error}", path.display()));
                files.insert(relative, text);
            }
        }
    }
    files
}

#[test]
fn the_fixture_s_documentation_passes_its_checks() {
    // So that the golden book shows documentation as it is meant to be written.
    let configurations = [geometry::extension(false)];
    assert_eq!(check_extension(geometry_docs(), configurations), Ok(()));
    // `ext.survey` requires `ext.geometry`, so each configuration of it is installed beside that extension,
    // and its links into it resolve among that extension's documentation.
    let survey_importer = |with_maps: bool| {
        ImporterBuilder::new()
            .with_stdlib(Stdlib::complete(StdlibConfig::default()))
            .with_extension(geometry::extension(false))
            .and_then(|importer| importer.with_extension(survey(with_maps)))
            .expect("each extension has its own name")
            .build()
    };
    assert_eq!(
        check_extension_with_importers(
            survey_docs(),
            &stdlib_input().with_extension(geometry_docs()),
            [survey_importer(false), survey_importer(true)],
        ),
        Ok(())
    );
    // The component's documentation links to the host's pages, so it is checked with them.
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false))
        .expect("an empty importer accepts any extension")
        .with_component(game())
        .expect("the component's name is free")
        .build();
    let input = DocSetInput::new()
        .with_extension(geometry_docs())
        .with_component(game_docs())
        .with_host_pages(host_pages());
    assert_eq!(check_host(&input, &importer), Ok(()));
}

#[test]
fn the_fixture_renders_as_the_golden_book() {
    let rendered: BTreeMap<String, String> = fixture_book()
        .files()
        .filter_map(|(path, text)| Some((path.to_string(), as_golden(path, text)?)))
        .collect();
    let root = golden_root();
    if std::env::var_os(BLESS).is_some() {
        if root.exists() {
            std::fs::remove_dir_all(&root).expect("the old golden book is removable");
        }
        for (path, text) in &rendered {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().expect("a file has a directory"))
                .expect("the golden book's directories are creatable");
            std::fs::write(&file, text).expect("the golden book is writable");
        }
    }
    let golden = read_tree(&root);
    let rendered_paths: Vec<&String> = rendered.keys().collect();
    let golden_paths: Vec<&String> = golden.keys().collect();
    assert_eq!(
        rendered_paths, golden_paths,
        "the book has the golden book's files; set {BLESS}=1 to rewrite the golden book"
    );
    for (path, text) in &rendered {
        assert_eq!(
            text, &golden[path],
            "{path} differs from the golden book's; set {BLESS}=1 to rewrite the golden book"
        );
    }
}

#[test]
fn the_book_has_a_page_and_a_contents_entry_for_each_core_document() {
    let book = fixture_book();
    let summary = file(&book, "src/SUMMARY.md");
    let core = DocSetInput::new();
    let introduction = core
        .introduction()
        .iter()
        .map(|docs| format!("intro/{}.md", docs.name().replace('.', "/")));
    let language = core
        .language()
        .iter()
        .map(|docs| format!("lang/{}.md", docs.name().replace('.', "/")));
    let pages = std::iter::once("globals.md".to_string())
        .chain(introduction)
        .chain(language);
    for page in pages {
        file(&book, &format!("src/{page}"));
        assert!(
            summary.contains(&format!("]({page})")),
            "the table of contents lists {page}:\n{summary}"
        );
    }
}

#[test]
fn a_link_to_a_page_about_the_language_leads_to_it() {
    let page = DocSetInput::new().language()[0].name().to_string();
    let markdown = format!(
        r"# Linking

To [the page](frost:lang.{page}).
"
    );
    let set = set_with_extension(ModuleMarkdown::new(MarkdownSource::new(
        "linking", "a test", markdown,
    )));
    let book = render(&set, PROGRAM);
    let expected = format!("[the page](../lang/{}.md)", page.replace('.', "/"));
    let linking = file(&book, "src/ext/linking.md");
    assert!(
        linking.contains(&expected),
        "the link leads up from `ext/` to the page: {linking}"
    );
}

#[test]
fn a_link_to_the_globals_document_leads_to_its_page_which_names_the_referrer() {
    let markdown = r"# Linking

To [the globals](frost:lang.globals).
";
    let set = set_with_extension(ModuleMarkdown::new(MarkdownSource::new(
        "linking", "a test", markdown,
    )));
    let book = render(&set, PROGRAM);
    let linking = file(&book, "src/ext/linking.md");
    assert!(
        linking.contains("[the globals](../globals.md)"),
        "the link leads up from `ext/` to the globals' page: {linking}"
    );
    let globals = file(&book, "src/globals.md");
    let (_, referrers) = globals
        .rsplit_once("\n## Referenced by\n")
        .expect("the globals' page names its referrers");
    assert!(
        referrers.contains("[`ext.linking`](ext/linking.md)"),
        "the globals' page names the document linking to it: {referrers}"
    );
}

#[test]
fn an_entry_s_heading_in_the_book_is_its_path_and_anchor_whatever_its_kind() {
    let markdown = r"# Kinds

Entries of each kind.

## `double`

Doubles a number.

```frost signature
kinds.double(n)
```

## `units` {.namespace}

Units of measure.

## `full_turn`

The degrees in a full turn.
";
    let set = set_with_extension(ModuleMarkdown::new(MarkdownSource::new(
        "kinds", "a test", markdown,
    )));
    let book = render(&set, PROGRAM);
    let page = file(&book, "src/ext/kinds.md");
    let headings: Vec<&str> = page
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## `double` {#item.double}",
            "## `units` {#item.units}",
            "## `full_turn` {#item.full_turn}",
        ],
        "an entry's heading in the book is its path and anchor alone, whatever its kind: {page}"
    );
}

#[test]
fn a_link_to_a_section_of_a_page_leads_to_its_heading_s_anchor() {
    let set = DocSet::build(&stdlib_input()).expect("the core's documentation builds");
    let (page, name) = pages_of(&set, PageFamily::Language)
        .into_iter()
        .find_map(|page| Some((page.name.clone(), section_names(&page.body).pop()?)))
        .expect("a page about the language has a section");
    let markdown = format!(
        r"# Linking

To [the rule](frost:lang.{page}#{name}).
"
    );
    let set = set_with_extension(ModuleMarkdown::new(MarkdownSource::new(
        "linking", "a test", markdown,
    )));
    let book = render(&set, PROGRAM);
    let page_file = format!("lang/{}.md", page.replace('.', "/"));
    let expected = format!("[the rule](../{page_file}#section.{name})");
    let linking = file(&book, "src/ext/linking.md");
    assert!(
        linking.contains(&expected),
        "the link leads up from `ext/` to the page's section: {linking}"
    );
    let heading = format!(" {{#section.{name}}}\n");
    assert!(
        file(&book, &format!("src/{page_file}")).contains(&heading),
        "the section's heading carries its anchor, {heading:?}"
    );
}

/// The book's page for `ext.linked`, documented by `linked_markdown`, in a set whose host page `host.linking` is `linking_markdown`.
fn linked_page(linked_markdown: &str, linking_markdown: &str) -> String {
    let input = DocSetInput::new()
        .with_extension(ModuleMarkdown::new(MarkdownSource::new(
            "linked",
            "the linked docs",
            linked_markdown.to_string(),
        )))
        .with_host_pages([MarkdownSource::new(
            "linking",
            "the linking page",
            linking_markdown.to_string(),
        )]);
    let set = DocSet::build(&input).unwrap_or_else(|error| panic!("the set builds: {error}"));
    file(&render(&set, PROGRAM), "src/ext/linked.md").to_string()
}

#[test]
fn an_entry_or_type_says_what_links_to_it_after_its_own_text() {
    let linked = r"# Linked

Documentation linked to.

## `plain`

A constant.

It has more text.

## `sectioned`

A constant with a section.

### Details

About the constant.

## `rng` {.type}

A generator.

### `rng.int`

A number, from the [`rng`].

```frost signature
rng.int()
```
";
    let linking = r"# Linking

To [one](frost:ext.linked.plain), [again](frost:ext.linked.plain), [two](frost:ext.linked.sectioned), and [three](frost:ext.linked.rng).
";
    let expected = r"# Linked

Documentation linked to.

## `plain` {#item.plain}

A constant.

It has more text.

Referenced by: [`host.linking`](../program/linking.md)

## `sectioned` {#item.sectioned}

A constant with a section.

Referenced by: [`host.linking`](../program/linking.md)

### Details {#section.details}

About the constant.

## Type `rng` {#type.rng}

A generator.

Referenced by: [`host.linking`](../program/linking.md), [`ext.linked.rng.int`](#item.rng.int)

### `rng.int` {#item.rng.int}

A number, from the [`rng`](#type.rng).

```
rng.int()
```
";
    let page = linked_page(linked, linking);
    assert_eq!(
        page, expected,
        "each item linked to names each referrer once, before any heading within it; `rng.int`, linked to by nothing, names none"
    );
}

#[test]
fn a_page_says_in_a_last_section_what_links_to_it_or_its_sections() {
    let linked = r"# Linked

Documentation linked to, with [a section](frost:ext.linked#details) and [an entry](frost:ext.linked.plain).

## Details

About it.

## `plain`

A constant, told of under [the details](frost:ext.linked#details).
";
    let linking = r"# Linking

To [the page](frost:ext.linked), and [its details](frost:ext.linked#details).
";
    let page = linked_page(linked, linking);
    let (_, last_section) = page.rsplit_once("\n## ").expect("the page has a section");
    assert_eq!(
        last_section,
        r"Referenced by

[`host.linking`](../program/linking.md), [`ext.linked.plain`](#item.plain)
",
        "the page names once each referrer to it or a section of it, but not itself:\n{page}"
    );
}

#[test]
fn what_nothing_else_links_to_says_nothing_of_references() {
    let linked = r"# Linked

Documentation [linking to itself](frost:ext.linked), and to its own [details](frost:ext.linked#details).

## Details

About it.

## `plain`

A constant, [this one](frost:ext.linked.plain).

## `rng` {.type}

A generator, [this one](frost:ext.linked.rng).
";
    let page = linked_page(linked, "# Linking\n\nTo nothing.\n");
    assert!(
        !page.contains("Referenced by"),
        "neither the page nor an item of it is said to refer to itself:\n{page}"
    );
}

#[test]
fn a_global_is_named_as_a_referrer_by_its_bare_name() {
    let set = DocSet::build(&DocSetInput::new()).expect("the core's documentation builds");
    let book = render(&set, PROGRAM);
    // `filter` is chosen for being a global that others refer to.
    let filter = Target::Entry {
        document: DocumentId::Globals,
        path: "filter".to_string(),
    };
    let global = set
        .references()
        .referenced_by(&filter)
        .find_map(|referrer| match referrer {
            Target::Entry {
                document: DocumentId::Globals,
                path,
            } if path != "filter" => Some(path),
            _ => None,
        })
        .expect("a global refers to `filter`");
    let expected = format!("[`{global}`](#item.{global})");
    let globals = file(&book, "src/globals.md");
    let referrers: Vec<&str> = globals
        .split_once("## `filter` {#item.filter}")
        .expect("the globals document `filter`")
        .1
        .lines()
        .find_map(|line| line.strip_prefix("Referenced by: "))
        .expect("`filter` names its referrers")
        .split(", ")
        .collect();
    assert!(
        referrers.contains(&expected.as_str()),
        "`filter` names the global {global} by its name alone: {referrers:?}"
    );
}

#[test]
fn the_globals_document_is_named_as_a_referrer_by_a_path_of_the_language_reference() {
    let set = DocSet::build(&DocSetInput::new()).expect("the core's documentation builds");
    let book = render(&set, PROGRAM);
    let globals = Target::Document {
        document: DocumentId::Globals,
    };
    let page = set
        .references()
        .iter()
        .find_map(|(target, referrers)| match target {
            Target::Document {
                document:
                    DocumentId::Page {
                        family: PageFamily::Language,
                        name,
                    },
            } if referrers.contains(&globals) && !name.contains('.') => Some(name),
            _ => None,
        })
        .expect("the globals' document links to a page about the language");
    let page = file(&book, &format!("src/lang/{page}.md"));
    let (_, referrers) = page
        .rsplit_once("\n## Referenced by\n")
        .expect("the page names its referrers");
    assert!(
        referrers.contains("[`lang.globals`](../globals.md)"),
        "the page names the globals' document as `lang.globals`: {referrers}"
    );
}

/// The headings of the parts of `summary`, a book's table of contents, in order.
fn part_headings(summary: &str) -> Vec<&str> {
    summary
        .lines()
        .filter_map(|line| line.strip_prefix("# "))
        .filter(|heading| *heading != "Summary")
        .collect()
}

#[test]
fn the_host_s_pages_are_a_part_headed_by_the_program_after_the_language_reference() {
    // With a standard library module, so that its part follows the host's.
    let input = DocSetInput::new()
        .with_stdlib(&Stdlib::contained(StdlibConfig::default()))
        .with_component(game_docs())
        .with_extension(geometry_docs())
        .with_host_pages(host_pages());
    let set = DocSet::build(&input).expect("the set builds");
    let book = render(&set, "my-program");
    let summary = file(&book, "src/SUMMARY.md");
    assert_eq!(
        part_headings(summary),
        [
            "Introduction",
            "Language reference",
            "my-program",
            "Standard library",
            "Extensions",
            "Host",
        ],
        "the host's pages come after the language reference, globals and all, and before the standard library:\n{summary}"
    );
    let program_part = summary
        .split("# my-program\n")
        .nth(1)
        .and_then(|rest| rest.split("\n# ").next())
        .expect("the summary has the program's part");
    assert_eq!(
        program_part.trim(),
        [
            "- [Running scripts](program/running.md)",
            "    - [Arguments](program/running/arguments.md)",
            "- [The game, as the fixture plays it](program/game.md)",
        ]
        .join("\n"),
        "each page is listed in order, under `program/`, a page under another nested under it"
    );
}

#[test]
fn the_program_s_name_heading_its_part_is_escaped() {
    let book = render(&fixture_set(), "*not emphasis*");
    let summary = file(&book, "src/SUMMARY.md");
    assert!(
        summary.contains("# \\*not emphasis\\*\n"),
        "the heading shows the name as written:\n{summary}"
    );
}

#[test]
fn a_book_without_host_pages_has_no_program_part() {
    let input = stdlib_input()
        .with_extension(geometry_docs())
        .with_extension(survey_docs());
    let book = render(&DocSet::build(&input).expect("the set builds"), "unused");
    let summary = file(&book, "src/SUMMARY.md");
    assert!(
        !summary.contains("unused") && !summary.contains("](program/"),
        "the program's name is unused:\n{summary}"
    );
    assert!(
        !book
            .files()
            .any(|(path, _)| path.starts_with("src/program/")),
        "no page is written under `program/`"
    );
}

#[test]
fn a_host_page_and_a_component_of_one_name_each_have_a_page() {
    let book = fixture_book();
    let page = file(&book, "src/program/game.md");
    let component = file(&book, "src/host/game.md");
    assert!(
        page.starts_with("# The game, as the fixture plays it\n"),
        "the host's page `game` is its own: {page}"
    );
    assert!(
        component.starts_with("# Game\n"),
        "the component `game` is its own: {component}"
    );
    assert!(
        page.contains("[`game`](../host/game.md)"),
        "the page links to the component: {page}"
    );
    let running = file(&book, "src/program/running.md");
    assert!(
        running.contains("[the game's own page](game.md)"),
        "a link to the page leads to it, not to the component: {running}"
    );
    assert!(
        component.contains("[the host's page](../program/running.md)"),
        "the component's documentation links to the host's page: {component}"
    );
}

#[test]
fn the_book_is_titled_for_the_language_and_sets_smart_punctuation() {
    let book = fixture_book();
    let toml: toml::Table = file(&book, "book.toml")
        .parse()
        .unwrap_or_else(|error| panic!("the configuration is TOML: {error}"));
    assert_eq!(
        toml["book"]["title"].as_str(),
        Some("Frost"),
        "the title is the language's, not the program's: {toml}"
    );
    assert_eq!(
        toml["output"]["html"]["smart-punctuation"].as_bool(),
        Some(true),
        "smart punctuation is on, whatever mdbook's default: {toml}"
    );
}

#[test]
fn the_contents_list_a_page_without_the_title_it_is_nested_under() {
    // `roads` follows deeper and sibling pages, which are not its parents.
    // The last two: a title of its own, and one beginning like its parent's without naming something within it.
    let atlas = ModuleMarkdown::new(titled("atlas", "ext.atlas", &[]))
        .with_namespace(titled("atlas.land", "ext.atlas.land", &[]))
        .with_namespace(titled("atlas.land.plots", "ext.atlas.land.plots", &[]))
        .with_namespace(titled("atlas.roads", "ext.atlas.roads", &[]))
        .with_namespace(titled("atlas.sea", "The sea", &[]))
        .with_namespace(titled("atlas.sky", "ext.atlases", &[]));
    let input = stdlib_input().with_extension(atlas).with_host_pages([
        titled("tool", "tool", &[]),
        titled("tool.run", "tool.run", &[]),
    ]);
    let set = DocSet::build(&input).unwrap_or_else(|error| panic!("the set builds: {error}"));
    let book = render(&set, PROGRAM);
    let summary = file(&book, "src/SUMMARY.md");
    let (_, extensions) = summary
        .split_once("# Extensions\n")
        .expect("the contents have the extensions' part");
    assert_eq!(
        extensions.trim(),
        [
            "- [atlas](ext/atlas.md)",
            "    - [land](ext/atlas/land.md)",
            "        - [plots](ext/atlas/land/plots.md)",
            "    - [roads](ext/atlas/roads.md)",
            "    - [The sea](ext/atlas/sea.md)",
            "    - [ext.atlases](ext/atlas/sky.md)",
        ]
        .join("\n"),
        "a title is shortened by its nearest parent's, or by `ext` under the extensions' heading, only where it is within it"
    );
    assert!(
        summary.contains("\n- [math](std/math.md)\n"),
        "a standard library module is listed without `std`, which the heading tells: {summary}"
    );
    assert!(
        file(&book, "src/std/math.md").starts_with("# std.math\n"),
        "the module's page keeps its whole title"
    );
    assert!(
        summary.contains("- [tool](program/tool.md)\n    - [run](program/tool/run.md)\n"),
        "a page under a page is shortened alike: {summary}"
    );
    let plots = file(&book, "src/ext/atlas/land/plots.md");
    assert!(
        plots.starts_with("# ext.atlas.land.plots\n"),
        "the page itself keeps its whole title: {plots}"
    );
}

/// Collects every event at the level of a warning or above.
struct Warnings(Arc<Mutex<Vec<String>>>);

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Warnings {
    fn on_event(&self, event: &tracing::Event<'_>, _: tracing_subscriber::layer::Context<'_, S>) {
        if *event.metadata().level() <= tracing::Level::WARN {
            let mut message = String::new();
            event.record(&mut MessageVisitor(&mut message));
            self.0.lock().unwrap().push(message);
        }
    }
}

/// Writes an event's fields as text.
struct MessageVisitor<'a>(&'a mut String);

impl tracing::field::Visit for MessageVisitor<'_> {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.0.push_str(&format!("{}: {value:?} ", field.name()));
    }
}

/// The book, written to a temporary directory and built there by mdbook, with the warnings mdbook logged.
struct Built {
    directory: tempfile::TempDir,
    warnings: Vec<String>,
}

impl Built {
    fn of(book: &Book) -> Self {
        use tracing_subscriber::layer::SubscriberExt;

        let directory = tempfile::tempdir().expect("a temporary directory");
        book.write_to(directory.path())
            .expect("the book is writable");
        let warnings = Arc::new(Mutex::new(Vec::new()));
        let subscriber = tracing_subscriber::registry().with(Warnings(Arc::clone(&warnings)));
        tracing::subscriber::with_default(subscriber, || {
            mdbook_driver::MDBook::load(directory.path())
                .expect("mdbook loads the book")
                .build()
                .expect("mdbook builds the book");
        });
        let warnings = warnings.lock().unwrap().clone();
        Self {
            directory,
            warnings,
        }
    }

    /// The HTML mdbook wrote for the page at `page`, a path within `src`, as `ext/geometry.md`.
    fn html(&self, page: &str) -> String {
        let path = Path::new("book").join(page).with_extension("html");
        std::fs::read_to_string(self.directory.path().join(&path))
            .unwrap_or_else(|error| panic!("mdbook wrote {}: {error}", path.display()))
    }
}

/// The content of a page's HTML: what lies between `<main>` and `</main>`, leaving out mdbook's navigation.
fn main_content(html: &str) -> &str {
    let start = html.find("<main>").expect("the page has a <main>");
    let end = html.find("</main>").expect("the page's <main> ends");
    &html[start..end]
}

/// The value of each `href` in `html`.
fn hrefs(html: &str) -> Vec<&str> {
    html.split("href=\"")
        .skip(1)
        .map(|rest| &rest[..rest.find('"').expect("an href is quoted")])
        .collect()
}

#[test]
fn an_unmodified_mdbook_builds_the_book_without_warnings() {
    let book = fixture_book();
    let built = Built::of(&book);
    assert_eq!(
        built.warnings,
        Vec::<String>::new(),
        "mdbook warns of nothing"
    );

    let source = read_tree(&built.directory.path().join("src"));
    let written: BTreeMap<String, String> = book
        .files()
        .filter_map(|(path, text)| Some((path.strip_prefix("src/")?.to_string(), text.to_string())))
        .collect();
    assert_eq!(
        source, written,
        "mdbook made no page of its own: every page the table of contents names is the book's"
    );
}

#[test]
fn every_link_within_the_book_leads_to_a_page_and_anchor_it_has() {
    let book = fixture_book();
    let built = Built::of(&book);
    let pages = book
        .files()
        .filter_map(|(path, _)| path.strip_prefix("src/"))
        .filter(|page| *page != "SUMMARY.md");
    let mut links_followed = 0;
    for page in pages {
        let html = built.html(page);
        for href in hrefs(main_content(&html)) {
            if href.starts_with("https://") {
                continue;
            }
            let (file, fragment) = href.split_once('#').unwrap_or((href, ""));
            let target_page = if file.is_empty() {
                page.to_string()
            } else {
                let directory = Path::new(page).parent().expect("a page has a directory");
                let mut target = PathBuf::new();
                for component in directory.join(file).components() {
                    match component {
                        std::path::Component::ParentDir => {
                            assert!(target.pop(), "{href} in {page} leads out of the book");
                        }
                        component => target.push(component),
                    }
                }
                target.with_extension("md").to_string_lossy().into_owned()
            };
            let target = built.html(&target_page);
            if !fragment.is_empty() {
                assert!(
                    main_content(&target).contains(&format!("id=\"{fragment}\"")),
                    "{href} in {page} leads to an anchor {target_page} has"
                );
            }
            links_followed += 1;
        }
    }
    assert!(
        links_followed >= 10,
        "the fixture's links are followed, not skipped: {links_followed}"
    );
}

/// Documentation named `name`, titled by `title`, linking to each of `paths`.
fn titled(name: &'static str, title: &str, paths: &[&str]) -> MarkdownSource {
    let markdown = format!("# {title}\n\nA document.\n\n{}", links_section(paths));
    MarkdownSource::new(name, "a test", markdown)
}

#[test]
fn documents_whose_names_a_filesystem_or_mdbook_may_confuse_each_have_a_page() {
    // Names differing only in case, of each kind that a host or an extension chooses,
    // and `readme` beside `index`, which mdbook by default makes one page.
    let maps = ModuleMarkdown::new(titled(
        "maps",
        "Lowercase extension",
        &["json", "Json", "ext.Maps"],
    ))
    .with_namespace(titled("maps.json", "Lowercase namespace", &["Json"]))
    .with_namespace(titled("maps.Json", "Capital namespace", &["json"]));
    let input = DocSetInput::new()
        .with_extension(maps)
        .with_extension(ModuleMarkdown::new(titled(
            "Maps",
            "Capital extension",
            &["ext.maps"],
        )))
        .with_component(ModuleMarkdown::new(titled(
            "game",
            "Lowercase component",
            &["Game"],
        )))
        .with_component(ModuleMarkdown::new(titled(
            "Game",
            "Capital component",
            &["game"],
        )))
        .with_host_pages([
            titled(
                "index",
                "Index",
                &["host.readme", "host.README", "host.README.Notes"],
            ),
            titled("readme", "Lowercase readme", &["host.index"]),
            titled("README", "Capital readme", &["host.index"]),
            titled("README.Notes", "Page under a readme", &["host.README"]),
        ]);
    let set = DocSet::build(&input).unwrap_or_else(|error| panic!("the set builds: {error}"));
    let book = render(&set, PROGRAM);

    let ignoring_case: BTreeSet<String> = book
        .files()
        .map(|(path, _)| path.to_ascii_lowercase())
        .collect();
    // `book.toml` and the table of contents are the book's other files.
    assert_eq!(
        ignoring_case.len(),
        set.documents().count() + 2,
        "each document has a file of its own, ignoring case: {ignoring_case:#?}"
    );

    let built = Built::of(&book);
    assert_eq!(
        built.warnings,
        Vec::<String>::new(),
        "mdbook warns of nothing"
    );
    // Each page, its title, and where its links lead, in the order its documentation writes them.
    let expected: [(&str, &str, &[&str]); 10] = [
        (
            "ext/maps.md",
            "Lowercase extension",
            &["maps/json.html", "maps/-json.html", "-maps.html"],
        ),
        ("ext/-maps.md", "Capital extension", &["maps.html"]),
        ("ext/maps/json.md", "Lowercase namespace", &["-json.html"]),
        ("ext/maps/-json.md", "Capital namespace", &["json.html"]),
        ("host/game.md", "Lowercase component", &["-game.html"]),
        ("host/-game.md", "Capital component", &["game.html"]),
        (
            "program/index.md",
            "Index",
            &[
                "readme.html",
                "-r-e-a-d-m-e.html",
                "-r-e-a-d-m-e/-notes.html",
            ],
        ),
        ("program/readme.md", "Lowercase readme", &["index.html"]),
        ("program/-r-e-a-d-m-e.md", "Capital readme", &["index.html"]),
        (
            "program/-r-e-a-d-m-e/-notes.md",
            "Page under a readme",
            &["../-r-e-a-d-m-e.html"],
        ),
    ];
    for (page, title, links) in expected {
        let html = built.html(page);
        let content = main_content(&html);
        assert!(
            content.contains(&format!(">{title}</a></h1>")),
            "{page} is the page titled {title:?}:\n{content}"
        );
        let own_text = content
            .split_once("Referenced by")
            .map_or(content, |(own_text, _)| own_text);
        // mdbook makes each heading a link to itself.
        let leading_elsewhere: Vec<&str> = hrefs(own_text)
            .into_iter()
            .filter(|href| !href.starts_with('#'))
            .collect();
        assert_eq!(
            leading_elsewhere, links,
            "each link of {page} leads to the page it names, not to its near namesake"
        );
    }
}

#[test]
fn mdbook_shows_code_and_text_as_written() {
    let built = Built::of(&fixture_book());
    let geometry = built.html("ext/geometry.md");
    assert!(
        geometry.contains("<title>Geometry"),
        "a directive in a code span sets no title"
    );
    let content = main_content(&geometry);
    let shown = [
        "{{#title Replaced}}",
        "{{#include ../../book.toml}}",
        "{{#include a}}",
        "{{#playground b}}",
        "{{ #title Spaced}}",
        "{{#title\nSplit}}",
    ];
    for directive in shown {
        assert!(
            content.contains(directive),
            "the directive {directive} in code is shown, not followed:\n{content}"
        );
    }
    assert!(
        !content.contains("<dl>"),
        "a paragraph beginning with a colon is no definition:\n{content}"
    );
    let survey = main_content(&built.html("ext/survey.md")).to_string();
    assert!(
        !survey.contains("<ol"),
        "the text of a link beginning with a number is no list's number:\n{survey}"
    );
    assert!(
        survey.contains("<code>.find</code>"),
        "code as a link's text reads as written:\n{survey}"
    );
    assert!(
        survey.contains("<code>std.time</code>"),
        "an unavailable link's code joins the code before it, as written:\n{survey}"
    );
}
