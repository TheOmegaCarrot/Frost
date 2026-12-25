//! Sections: the names their headings make, and links to them, written `frost:<document>#<section>`.

use frostlang::{DocSetInput, MarkdownSource, ModuleMarkdown};
use frostlang_doc::{Block, DocSet, DocumentId, Link, PageFamily, Problem, Target};

use crate::geometry::{self, failures};
use crate::helpers::{
    linking_document, linking_page, links, links_section, page, pages_of, read_module, read_page,
    section_names, target_of,
};

// -- Names --

/// The name of each block of `body`, in order: a section's, or `None` for a section without one or a block of another kind.
fn names_of(body: &[Block]) -> Vec<Option<String>> {
    body.iter()
        .map(|block| match block {
            Block::Section { name, .. } => name.clone(),
            _ => None,
        })
        .collect()
}

#[test]
fn a_section_s_name_is_made_from_its_heading_s_text() {
    // `{e}` is a non-ASCII letter.
    let markdown = format!(
        r"# Names

How a heading names its section.

## Rest parameters

## Binding the whole value with `as`

## What `try_call` catches

## `a.b`-c

## ...Leading punctuation

## Trailing punctuation?!

## Runs -- of (punctuation),   and spaces

## *Emphasis*, **strong**, and [a link](https://example.com)

## UPPER, MiXeD, and 42

## Caf{e} au lait

## ?!
",
        e = '\u{e9}'
    );
    let page = read_page("names", &markdown);
    let expected = [
        Some("rest-parameters"),
        // A code span gives its code.
        Some("binding-the-whole-value-with-as"),
        Some("what-try-call-catches"),
        Some("a-b-c"),
        // Punctuation at either end leaves no `-`.
        Some("leading-punctuation"),
        Some("trailing-punctuation"),
        // A run of anything but ASCII letters and digits is one `-`.
        Some("runs-of-punctuation-and-spaces"),
        // Emphasis and a link give their text.
        Some("emphasis-strong-and-a-link"),
        Some("upper-mixed-and-42"),
        // A non-ASCII letter is one of the characters between words.
        Some("caf-au-lait"),
        // No ASCII letter or digit: no name.
        None,
    ]
    .map(|name| name.map(str::to_string));
    assert_eq!(names_of(&page.body), expected);
}

#[test]
fn an_entry_or_a_type_heading_makes_no_section() {
    let markdown = r"# Module

A module.

## `seed`

Seeds.

## `rng` {.type}

A generator.
";
    let module = read_module("module", markdown);
    assert!(
        matches!(
            module.body.as_slice(),
            [Block::Entry { .. }, Block::Type { .. }]
        ),
        "an entry and a type are no sections, though their headings would make names: {:?}",
        module.body
    );
}

#[test]
fn headings_making_no_name_may_repeat_and_entries_share_names_with_sections() {
    let markdown = r"# Module

A module.

## ?!

## ...

## Text

## `text`

Text, an entry beside the section of its name.
";
    // It reads, since only sections' names are unique, and only those that have them.
    let module = read_module("module", markdown);
    assert_eq!(section_names(&module.body), ["text"]);
}

// -- Resolution --

/// The extension's own document, with sections at the top, within an entry, and within a member of the type `pen` (`pen.cap`).
const OWN: &str = r"# Geometry

Shapes and their measures, as [rounding](frost:units#rounding) affects them.

## Measuring

How shapes are measured.

### `double`

Twice a number.

#### Doubling negatives

Twice a negative number is negative.

## `pen` {.type}

A pen.

### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```

### `pen.cap`

The pen's cap.

```frost signature
pen.cap()
```

#### Cap notes

Notes on the cap.
";

/// The document of the extension's namespace `units`, with a section within an entry (`units.third`).
const UNITS: &str = r"# Units

Conversions, used in [measuring](frost:ext.geometry#measuring).

## Rounding

Halves round down.

## `units.half`

Half a number.

## `units.third`

A third of a number.

### Third notes

Notes on thirds.
";

/// The extension's documentation: its own document followed by `more`, which begins with a `##` heading, and that of `units`.
fn docs(more: &str) -> ModuleMarkdown {
    ModuleMarkdown::new(MarkdownSource::new(
        "geometry",
        geometry::ORIGIN,
        format!("{OWN}\n{more}"),
    ))
    .with_namespace(MarkdownSource::new(
        "geometry.units",
        geometry::ORIGIN,
        UNITS,
    ))
}

/// The input of a set of the core's documentation and the extension's, documented with `more`:
/// it lacks every standard library module's.
fn input(more: &str) -> DocSetInput {
    DocSetInput::new().with_extension(docs(more))
}

/// A set of the core's documentation and the extension's, documented with `more`, or the problems of building it.
fn problems_or_set(more: &str) -> Result<DocSet, Vec<Problem>> {
    DocSet::build(&input(more)).map_err(|error| {
        error
            .failures()
            .iter()
            .map(|failure| failure.problem.clone())
            .collect()
    })
}

/// The set of the core's documentation and the extension's, documented with `more`, which must build.
fn set_with(more: &str) -> DocSet {
    problems_or_set(more).expect("the set builds")
}

/// The problems of building the set of [`set_with`], which must fail.
fn problems_with(more: &str) -> Vec<Problem> {
    problems_or_set(more).expect_err("the set fails to build")
}

fn own_document() -> DocumentId {
    DocumentId::Module {
        path: "ext.geometry".to_string(),
    }
}

fn units_document() -> DocumentId {
    DocumentId::Namespace {
        module: "ext.geometry".to_string(),
        namespace: "units".to_string(),
    }
}

fn section(document: DocumentId, name: &str) -> Target {
    Target::Section {
        document,
        name: name.to_string(),
    }
}

/// Checks that a link to each path of `cases`, written in the extension's own document and in a page, points to its target.
fn assert_targets(cases: &[(&str, Target)]) {
    let paths: Vec<&str> = cases.iter().map(|(path, _)| *path).collect();
    let input = input(&links_section(&paths)).with_host_pages([linking_page(&paths)]);
    let set = DocSet::build(&input).expect("the set builds");
    for (path, target) in cases {
        for from in [own_document(), linking_document()] {
            assert_eq!(
                target_of(&set, &from, path).as_ref(),
                Some(target),
                "`{path}` from {from}"
            );
        }
    }
}

#[test]
fn a_link_names_a_section_of_any_of_a_module_s_documents() {
    assert_targets(&[
        (
            "ext.geometry#measuring",
            section(own_document(), "measuring"),
        ),
        (
            "ext.geometry.units#rounding",
            section(units_document(), "rounding"),
        ),
        // Within an entry, a section is named by its document alone.
        (
            "ext.geometry#doubling-negatives",
            section(own_document(), "doubling-negatives"),
        ),
        // So too within an entry of a namespace's document, and within a type's member.
        (
            "ext.geometry.units#third-notes",
            section(units_document(), "third-notes"),
        ),
        (
            "ext.geometry#cap-notes",
            section(own_document(), "cap-notes"),
        ),
    ]);
}

#[test]
fn a_page_s_link_to_a_section_resolves_only_absolutely() {
    let input = input("").with_host_pages([linking_page(&["units#rounding"])]);
    let problems: Vec<Problem> = failures(DocSet::build(&input))
        .into_iter()
        .map(|failure| failure.problem)
        .collect();
    assert_eq!(
        problems,
        [Problem::BrokenSectionLink {
            path: "units".to_string(),
            section: "rounding".to_string(),
        }],
        "`units` is relative to the extension"
    );
}

#[test]
fn a_link_names_a_section_of_a_page() {
    let core = DocSet::build(&DocSetInput::new()).expect("the core's documentation builds");
    let sections: Vec<(String, Target)> = [PageFamily::Introduction, PageFamily::Language]
        .into_iter()
        .flat_map(|family| {
            pages_of(&core, family)
                .into_iter()
                .map(move |content| (family, content))
        })
        .flat_map(|(family, content)| {
            section_names(&content.body).into_iter().map(move |name| {
                let path = format!("{}.{}#{name}", family.prefix(), content.name);
                (path, section(page(family, &content.name), &name))
            })
        })
        .collect();
    assert!(
        !sections.is_empty(),
        "the pages about the language have sections"
    );
    let cases: Vec<(&str, Target)> = sections
        .iter()
        .map(|(path, target)| (path.as_str(), target.clone()))
        .collect();
    assert_targets(&cases);
}

#[test]
fn a_link_names_a_section_of_the_globals_document() {
    let core = DocSet::build(&DocSetInput::new()).expect("the core's documentation builds");
    let globals = core
        .document(&DocumentId::Globals)
        .expect("a set holds the globals' document");
    let name = section_names(&globals.body)
        .into_iter()
        .next()
        .expect("the globals' document has a section");
    let path = format!("lang.globals#{name}");
    assert_targets(&[(&path, section(DocumentId::Globals, &name))]);
}

#[test]
fn a_link_to_a_section_names_a_document_before_a_namesake() {
    // `units` names both the namespace's document and a type, but only a document has sections.
    let units_type = r"## `units` {.type}

A unit of measure.
";
    let with_link =
        |path: &str| problems_or_set(&format!("{units_type}\n{}", links_section(&[path])));
    let problems = with_link("units").expect_err("`units` alone is ambiguous");
    assert!(
        matches!(problems.as_slice(), [Problem::AmbiguousLink { path, .. }] if path == "units"),
        "{problems:?}"
    );
    let set = with_link("units#rounding").expect("the link to a section is not ambiguous");
    assert_eq!(
        target_of(&set, &own_document(), "units#rounding"),
        Some(section(units_document(), "rounding"))
    );
}

#[test]
fn a_set_fails_on_a_link_to_a_section_whose_path_names_no_document() {
    let broken = |path: &str, name: &str| Problem::BrokenSectionLink {
        path: path.to_string(),
        section: name.to_string(),
    };
    // An entry, a type, each of them absolutely, a global, and nothing.
    let problems = problems_with(&links_section(&[
        "double#doubling-negatives",
        "pen#ink",
        "ext.geometry.double#doubling-negatives",
        "ext.geometry.pen#ink",
        "map#x",
        "nowhere#x",
    ]));
    assert_eq!(
        problems,
        [
            broken("double", "doubling-negatives"),
            broken("pen", "ink"),
            broken("ext.geometry.double", "doubling-negatives"),
            broken("ext.geometry.pen", "ink"),
            broken("map", "x"),
            broken("nowhere", "x"),
        ]
    );
    assert_eq!(
        problems[0].to_string(),
        "the link to `double#doubling-negatives` resolves to nothing: `double` names no document, and only a document has sections"
    );
}

#[test]
fn a_set_fails_on_a_link_to_a_section_its_document_lacks() {
    let more = r"## Links

To [nothing](frost:units#nowhere) and [nothing either](frost:ext.geometry#rounding).
";
    let lacking = |path: &str, name: &str, document: DocumentId| Problem::UnknownSection {
        path: path.to_string(),
        section: name.to_string(),
        document,
    };
    let problems = problems_with(more);
    assert_eq!(
        problems,
        [
            lacking("units", "nowhere", units_document()),
            // `rounding` is a section of the namespace's document, not of the module's own.
            lacking("ext.geometry", "rounding", own_document()),
        ]
    );
    assert_eq!(
        problems[0].to_string(),
        "the link to `units#nowhere` names no section of `ext.geometry.units`"
    );
}

#[test]
fn the_set_s_links_to_sections_carry_their_targets() {
    let set = set_with("");
    let rounding = section(units_document(), "rounding");
    let measuring = section(own_document(), "measuring");
    let own = set
        .document(&own_document())
        .expect("the set holds the document");
    let units = set
        .document(&units_document())
        .expect("the set holds the document");
    // Each document's first link is its summary's.
    assert_eq!(
        links(own)[0],
        Link::Section {
            path: "units".to_string(),
            section: "rounding".to_string(),
            target: Some(rounding.clone()),
        },
        "the link holds its path and section as written, and its target"
    );
    assert_eq!(
        links(units)[0],
        Link::Section {
            path: "ext.geometry".to_string(),
            section: "measuring".to_string(),
            target: Some(measuring.clone()),
        }
    );
    let referrers = |target: &Target| {
        set.references()
            .referenced_by(target)
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        referrers(&rounding),
        [Target::Document {
            document: own_document()
        }]
    );
    assert_eq!(
        referrers(&measuring),
        [Target::Document {
            document: units_document()
        }]
    );
}

#[test]
fn a_link_to_a_section_of_a_standard_library_module_whose_documentation_a_set_lacks_has_no_target()
{
    let set = set_with(&links_section(&["std.math#rounding"]));
    assert_eq!(target_of(&set, &own_document(), "std.math#rounding"), None);
}

#[test]
fn a_link_to_a_section_of_an_extension_a_set_lacks_fails() {
    let more = r"## Links

To [the north](frost:ext.compass#north).
";
    assert_eq!(
        problems_with(more),
        [Problem::BrokenSectionLink {
            path: "ext.compass".to_string(),
            section: "north".to_string(),
        }],
        "the path names no document the set holds"
    );
}
