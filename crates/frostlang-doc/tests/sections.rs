//! Sections: the names their headings make, and links to them, written `frost:<document>#<section>`.

use frostlang::{HostComponent, ImporterBuilder, MarkdownSource, frost_fn};
use frostlang_doc::{
    Block, Disambiguator, DocSet, Document, DocumentId, Inline, LinkTarget, PageFamily, Problem,
    Resolution, ResolvedLink, Target,
};

use crate::geometry::{self, failures};
use crate::helpers::{code, page, section_names, text};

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
    let page = Document::read_page(&MarkdownSource::new("names", "a test", markdown))
        .expect("the page reads");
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
    let module = Document::read_module(&MarkdownSource::new("module", "a test", markdown))
        .expect("the module reads");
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
    let module = Document::read_module(&MarkdownSource::new("module", "a test", markdown))
        .expect("only sections' names are unique, and only those that have them");
    assert_eq!(section_names(&module.body), ["text"]);
}

#[test]
fn a_link_to_a_section_reads_back_from_its_markdown() {
    let markdown = r"# Links

To [the rule](frost:lang.functions#rest-parameters), [`lang.functions`](frost:lang.functions#rest-parameters), and [`lang.functions`].
";
    let page = Document::read_page(&MarkdownSource::new("links", "a test", markdown))
        .expect("the page reads");
    let section_link = |text: Inline| Inline::Link {
        target: LinkTarget::Section {
            path: "lang.functions".to_string(),
            section: "rest-parameters".to_string(),
        },
        text: vec![text],
    };
    let page_link = Inline::Link {
        target: LinkTarget::Frost {
            path: "lang.functions".to_string(),
            disambiguator: None,
        },
        text: vec![code("lang.functions")],
    };
    assert_eq!(
        page.summary,
        [
            text("To "),
            section_link(text("the rule")),
            text(", "),
            section_link(code("lang.functions")),
            text(", and "),
            page_link,
            text("."),
        ]
    );
    let written = page.to_markdown();
    assert!(
        written.contains("[`lang.functions`](frost:lang.functions#rest-parameters)"),
        "a link to a section is written inline even where its text is its path's code, as no shortcut names a section:\n{written}"
    );
    let reread = Document::read_page(&MarkdownSource::new("links", "a test", written.clone()))
        .unwrap_or_else(|error| panic!("the written page reads back: {error}\n{written}"));
    assert_eq!(reread, page, "the written page reads back as the page");
}

// -- Resolution --

#[frost_fn]
fn sketch() -> i64 {
    0
}

/// The extension's own document, with sections at the top, within an entry, within an entry
/// the configuration of [`set_with`] lacks (`extra`), and within a member of the type `pen` it lacks (`pen.cap`).
const OWN: &str = r"# Geometry

Shapes and their measures, as [rounding](frost:units#rounding) affects them.

## Measuring

How shapes are measured.

### `double`

Twice a number.

#### Doubling negatives

Twice a negative number is negative.

### `extra`

One more, where the host provides it.

#### Extra notes

Notes on one more.

## `pen` {.type}

A pen.

### `pen.ink`

The pen's ink.

```frost signature
pen.ink()
```

### `pen.cap`

The pen's cap, where the host provides it.

```frost signature
pen.cap()
```

#### Cap notes

Notes on the cap.
";

/// The document of the extension's namespace `units`, with a section within an entry no configuration provides (`units.third`).
const UNITS: &str = r"# Units

Conversions, used in [measuring](frost:ext.geometry#measuring).

## Rounding

Halves round down.

## `units.half`

Half a number.

## `units.third`

A third of a number, where the host provides it.

### Third notes

Notes on thirds.
";

/// The extension's documentation: its own document followed by `more`, which begins with a `##` heading, and that of `units`.
fn docs(more: &str) -> Vec<MarkdownSource> {
    vec![
        MarkdownSource::new("geometry", geometry::ORIGIN, format!("{OWN}\n{more}")),
        MarkdownSource::new("geometry.units", geometry::ORIGIN, UNITS),
    ]
}

/// A set of the extension, without `extra`, documented with `more`.
fn set_with(more: &str) -> DocSet {
    DocSet::from_importer(&importer(more)).expect("the set assembles, every link resolving")
}

/// A configuration of the extension, without `extra`, documented with `more`.
fn importer(more: &str) -> std::sync::Arc<frostlang::Importer> {
    ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(docs(more)))
        .expect("an empty importer accepts any extension")
        .build()
}

/// The problems of assembling a set of the extension, without `extra`, documented with `more`.
fn problems_with(more: &str) -> Vec<Problem> {
    failures(DocSet::from_importer(&importer(more)))
        .into_iter()
        .map(|failure| failure.problem)
        .collect()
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

/// A page about the language, from which links resolve only absolutely.
fn a_page() -> DocumentId {
    page(PageFamily::Language, "overview")
}

fn section(document: DocumentId, name: &str) -> Target {
    Target::Section {
        document,
        name: name.to_string(),
    }
}

/// Checks that `path`, written in each of `froms`, and looked up, resolves to `expected`.
fn assert_resolves(set: &DocSet, froms: &[DocumentId], path: &str, expected: &Resolution) {
    for from in froms {
        assert_eq!(&set.resolve(from, path), expected, "`{path}` from {from}");
    }
    assert_eq!(&set.lookup(path), expected, "`{path}` looked up");
}

#[test]
fn a_link_names_a_section_of_a_module_s_own_document() {
    let set = set_with("");
    let measuring = Resolution::Found(section(own_document(), "measuring"));
    assert_resolves(
        &set,
        &[
            own_document(),
            units_document(),
            a_page(),
            DocumentId::Globals,
        ],
        "ext.geometry#measuring",
        &measuring,
    );
}

#[test]
fn a_link_names_a_section_of_a_namespace_s_document() {
    let set = set_with("");
    let rounding = Resolution::Found(section(units_document(), "rounding"));
    assert_resolves(
        &set,
        &[own_document(), a_page()],
        "ext.geometry.units#rounding",
        &rounding,
    );
    for from in [own_document(), units_document()] {
        assert_eq!(
            set.resolve(&from, "units#rounding"),
            rounding,
            "relative to the module, from {from}"
        );
    }
    assert_eq!(
        set.resolve(&a_page(), "units#rounding"),
        Resolution::Broken,
        "a page resolves only absolutely"
    );
}

#[test]
fn a_section_within_an_entry_is_named_by_its_document_alone() {
    let set = set_with("");
    assert_resolves(
        &set,
        &[own_document(), a_page()],
        "ext.geometry#doubling-negatives",
        &Resolution::Found(section(own_document(), "doubling-negatives")),
    );
    assert_resolves(
        &set,
        &[own_document(), a_page()],
        "ext.geometry.double#doubling-negatives",
        &Resolution::Broken,
    );
}

#[test]
fn a_link_names_a_section_of_a_page() {
    let set = set_with("");
    let pages = set
        .introduction()
        .iter()
        .map(|content| (PageFamily::Introduction, content))
        .chain(
            set.language()
                .iter()
                .map(|content| (PageFamily::Language, content)),
        );
    let mut resolved = 0;
    for (family, content) in pages {
        let document = page(family, &content.name);
        for name in section_names(&content.body) {
            let path = format!("{}.{}#{name}", family.prefix(), content.name);
            assert_resolves(
                &set,
                &[own_document(), a_page()],
                &path,
                &Resolution::Found(section(document.clone(), &name)),
            );
            resolved += 1;
        }
    }
    assert!(resolved > 0, "the pages about the language have sections");
}

#[test]
fn a_link_to_a_section_names_a_document_before_a_namesake() {
    // `units` names both the namespace's document and a type, but only a document has sections.
    let more = r"## `units` {.type}

A unit of measure.
";
    let set = set_with(more);
    let units_type = Target::Type {
        document: own_document(),
        name: "units".to_string(),
    };
    let Resolution::Ambiguous(targets) = set.resolve(&own_document(), "units") else {
        panic!("`units` alone is ambiguous");
    };
    assert!(targets.contains(&units_type), "{targets:?}");
    assert_eq!(
        set.resolve(&own_document(), "units#rounding"),
        Resolution::Found(section(units_document(), "rounding"))
    );
}

#[test]
fn a_link_to_a_section_of_an_entry_or_a_type_resolves_to_nothing() {
    let set = set_with("");
    let cases = [
        (own_document(), "double#doubling-negatives"),
        (own_document(), "pen#x"),
        (a_page(), "ext.geometry.pen#x"),
        (own_document(), "map#x"),
        (own_document(), "nowhere#x"),
    ];
    for (from, path) in cases {
        assert_eq!(
            set.resolve(&from, path),
            Resolution::Broken,
            "`{path}` from {from}"
        );
    }
}

#[test]
fn a_set_fails_on_a_link_to_a_section_whose_path_names_no_document() {
    let more = r"## Links

To [doubling](frost:double#doubling-negatives), [the pen](frost:pen#ink), and [nothing](frost:nowhere#x).
";
    let broken = |path: &str, name: &str| Problem::BrokenSectionLink {
        path: path.to_string(),
        section: name.to_string(),
    };
    let problems = problems_with(more);
    assert_eq!(
        problems,
        [
            broken("double", "doubling-negatives"),
            broken("pen", "ink"),
            broken("nowhere", "x"),
        ]
    );
    assert_eq!(
        problems[0].to_string(),
        "the link to `double#doubling-negatives` resolves to nothing: `double` names no document, and only a document has sections"
    );
    let set = set_with("");
    for (path, name) in [
        ("double", "doubling-negatives"),
        ("pen", "ink"),
        ("nowhere", "x"),
    ] {
        assert_eq!(
            set.resolve_section_link(&own_document(), path, name),
            Resolution::Broken,
            "`{path}#{name}` by its parts"
        );
    }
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
    let set = set_with("");
    assert_eq!(
        set.resolve(&own_document(), "units#nowhere"),
        Resolution::Broken
    );
    assert_eq!(
        set.resolve_section_link(&own_document(), "units", "nowhere"),
        Resolution::Broken,
        "by its parts"
    );
}

#[test]
fn a_link_to_a_section_with_a_disambiguator_resolves_to_nothing() {
    let set = set_with("");
    for disambiguator in [
        Disambiguator::Type,
        Disambiguator::Item,
        Disambiguator::Global,
    ] {
        let written = format!("{}units#rounding", disambiguator.prefix());
        assert_eq!(
            set.resolve(&own_document(), &written),
            Resolution::Broken,
            "`{written}`"
        );
        assert_eq!(
            set.lookup(&format!(
                "{}ext.geometry.units#rounding",
                disambiguator.prefix()
            )),
            Resolution::Broken,
            "`{written}` looked up absolutely"
        );
    }
    let rounding = Resolution::Found(section(units_document(), "rounding"));
    assert_eq!(
        set.resolve(&own_document(), "units#rounding"),
        rounding,
        "without one"
    );
    assert_eq!(
        set.resolve_section_link(&own_document(), "units", "rounding"),
        rounding,
        "without one, by its parts, which take no disambiguator"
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
    let link_in = |content: &Document<ResolvedLink>| match &content.summary[1] {
        Inline::Link { target, .. } => target.clone(),
        other => panic!("the summary's second element is a link, not {other:?}"),
    };
    assert_eq!(
        link_in(own),
        ResolvedLink::Section {
            path: "units".to_string(),
            section: "rounding".to_string(),
            target: Some(rounding.clone()),
        },
        "the link holds its path and section as written, and its target"
    );
    assert_eq!(
        link_in(units),
        ResolvedLink::Section {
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
fn a_set_gives_the_block_of_a_section() {
    let set = set_with("");
    // The plain title of the section's block.
    let title = |document: DocumentId, name: &str| {
        let target = section(document, name);
        match set.block(&target) {
            Some(Block::Section { title, .. }) => match title.as_slice() {
                [Inline::Text { text }] => text.clone(),
                other => panic!("{target} has a plain title, not {other:?}"),
            },
            other => panic!("{target} is a section's block, not {other:?}"),
        }
    };
    assert_eq!(title(own_document(), "measuring"), "Measuring");
    assert_eq!(
        title(own_document(), "doubling-negatives"),
        "Doubling negatives",
        "a section within an entry"
    );
    assert_eq!(title(units_document(), "rounding"), "Rounding");
    assert!(
        set.block(&section(own_document(), "rounding")).is_none(),
        "a document holds only its own sections"
    );
    assert!(
        set.record(&section(own_document(), "measuring")).is_none(),
        "the index lists no sections"
    );
}

/// The target of each link to a section in the section of links that ends the extension's own document in `set`.
fn targets_of_section_links(set: &DocSet) -> Vec<Option<Target>> {
    let own = set
        .document(&own_document())
        .expect("the set holds the document");
    let Some(Block::Section { content, .. }) = own.body.last() else {
        panic!("the document ends with the section of links");
    };
    let [Block::Paragraph { text }] = content.as_slice() else {
        panic!("the section is one paragraph");
    };
    text.iter()
        .filter_map(|inline| match inline {
            Inline::Link {
                target: ResolvedLink::Section { target, .. },
                ..
            } => Some(target.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_link_to_a_section_of_what_a_set_leaves_out_is_unavailable() {
    let more = r"## Links

To [the north](frost:ext.compass#north) and [extra notes](frost:ext.geometry#extra-notes).
";
    let set = set_with(more);
    assert_eq!(
        targets_of_section_links(&set),
        [None, None],
        "an extension the set lacks, and a section within an entry it drops, are unavailable"
    );
    assert_eq!(
        set.resolve(&own_document(), "ext.geometry#extra-notes"),
        Resolution::Unavailable
    );
    assert_eq!(
        set.resolve_section_link(&own_document(), "ext.geometry", "extra-notes"),
        Resolution::Unavailable,
        "by its parts"
    );
    assert_eq!(set.lookup("ext.compass#north"), Resolution::Unavailable);

    // A complete set keeps every entry, and lacks no extension.
    let complete = DocSet::complete(&[docs("")]).expect("every link resolves");
    assert_eq!(
        complete.lookup("ext.geometry#extra-notes"),
        Resolution::Found(section(own_document(), "extra-notes"))
    );
    let problems: Vec<Problem> = failures(DocSet::complete(&[docs(more)]))
        .into_iter()
        .map(|failure| failure.problem)
        .collect();
    assert_eq!(
        problems,
        [Problem::BrokenSectionLink {
            path: "ext.compass".to_string(),
            section: "north".to_string(),
        }]
    );
}

#[test]
fn a_link_to_a_section_within_a_namespace_s_entry_or_a_member_a_set_drops_is_unavailable() {
    let more = r"## Links

To [thirds](frost:units#third-notes) and [the cap](frost:ext.geometry#cap-notes).
";
    let set = set_with(more);
    assert_eq!(
        targets_of_section_links(&set),
        [None, None],
        "a section within an entry of a namespace's document, and one within a member of a type, each dropped, are unavailable"
    );
    assert_eq!(
        set.lookup("ext.geometry.units#third-notes"),
        Resolution::Unavailable
    );
    assert_eq!(
        set.lookup("ext.geometry#cap-notes"),
        Resolution::Unavailable
    );

    // A complete set keeps every entry and member.
    let third_notes = section(units_document(), "third-notes");
    let cap_notes = section(own_document(), "cap-notes");
    let complete = DocSet::complete(&[docs(more)]).expect("every link resolves");
    assert_eq!(
        targets_of_section_links(&complete),
        [Some(third_notes.clone()), Some(cap_notes.clone())]
    );
    assert_eq!(
        complete.lookup("ext.geometry.units#third-notes"),
        Resolution::Found(third_notes)
    );
    assert_eq!(
        complete.lookup("ext.geometry#cap-notes"),
        Resolution::Found(cap_notes)
    );
}

#[test]
fn a_link_to_a_section_whose_path_names_several_documents_fails() {
    // The host component `lang` documents its namespace `overview`, whose document shares its path with a page.
    let component = HostComponent::builder("lang")
        .module("overview", |overview| overview.function(sketch_frost()))
        .build()
        .with_docs([
            MarkdownSource::new(
                "lang",
                "the component docs",
                r"# Lang

A host component.
",
            ),
            MarkdownSource::new(
                "lang.overview",
                "the component docs",
                r"# Overview

A namespace.

## Notes

Notes.
",
            ),
        ]);
    let more = r"## Links

To [notes](frost:lang.overview#notes).
";
    let configuration = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(docs(more)))
        .expect("an empty importer accepts any extension")
        .with_component(component)
        .expect("the component's name is free")
        .build();
    // The core's own links to the page are ambiguous too; only the extension's link is of interest.
    let problems: Vec<Problem> = failures(DocSet::from_importer(&configuration))
        .into_iter()
        .filter(|failure| failure.location.document == own_document())
        .map(|failure| failure.problem)
        .collect();
    assert_eq!(
        problems,
        [Problem::AmbiguousSectionLink {
            path: "lang.overview".to_string(),
            section: "notes".to_string(),
            documents: vec![
                DocumentId::Namespace {
                    module: "lang".to_string(),
                    namespace: "overview".to_string(),
                },
                a_page(),
            ],
        }]
    );
    assert_eq!(
        problems[0].to_string(),
        "the link to `lang.overview#notes` may name a section of any of `lang.overview`; `lang.overview`"
    );
}
