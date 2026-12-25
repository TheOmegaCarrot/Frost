//! What a built `DocSet` holds: each link's target, wherever the link is; its index of what it documents;
//! and what refers to each target.

use std::collections::BTreeSet;

use frostlang::stdlib::StdlibConfig;
use frostlang::{DocSetInput, MarkdownSource, ModuleMarkdown, Stdlib};
use frostlang_doc::{
    Block, Disambiguator, DocSet, Document, DocumentId, IndexRecord, ItemKind, Link, PageFamily,
    Problem, Target,
};

use crate::geometry::{self, failures};
use crate::helpers::{frost_links, links, page, section_names};

/// The extension's document.
fn geometry_document() -> DocumentId {
    DocumentId::Module {
        path: "ext.geometry".to_string(),
    }
}

fn geometry_entry(path: &str) -> Target {
    Target::Entry {
        document: geometry_document(),
        path: path.to_string(),
    }
}

fn global_entry(path: &str) -> Target {
    Target::Entry {
        document: DocumentId::Globals,
        path: path.to_string(),
    }
}

/// A set of the core's documentation, the complete standard library's, and the extension's, documented with `more`.
fn geometry_set_with_stdlib(more: &str) -> DocSet {
    let input = DocSetInput::new()
        .with_stdlib(&Stdlib::complete(StdlibConfig::default()))
        .with_extension(geometry::docs(more));
    DocSet::build(&input).expect("the set builds, every link resolving")
}

/// The content of the extension's document in `set`.
fn geometry_content(set: &DocSet) -> &Document {
    set.document(&geometry_document())
        .expect("the extension's document is the set's")
}

// -- Resolved links --

/// Links to the extension, to the core, into a standard library module the set lacks, and to a URL.
const LINKS: &str = r"## Links

To [`double`], [`type@pen`], [`ext.geometry`], [`lang.overview`], [`lang.globals`], [`global@map`],
[`std.math.floor`], and [a site](https://example.com).
";

#[test]
fn each_frost_link_holds_what_it_writes_and_its_target_and_a_url_stays_a_url() {
    let set = geometry::set(LINKS);
    let frost = |path: &str, disambiguator, target| Link::Frost {
        path: path.to_string(),
        disambiguator,
        target,
    };
    let document = |document| Some(Target::Document { document });
    let pen = Target::Type {
        document: geometry_document(),
        name: "pen".to_string(),
    };
    assert_eq!(
        links(geometry_content(&set)),
        [
            // From the summary of `double`.
            frost("units.half", None, Some(geometry_entry("units.half"))),
            frost("double", None, Some(geometry_entry("double"))),
            frost("pen", Some(Disambiguator::Type), Some(pen)),
            frost("ext.geometry", None, document(geometry_document())),
            frost(
                "lang.overview",
                None,
                document(page(PageFamily::Language, "overview"))
            ),
            frost("lang.globals", None, document(DocumentId::Globals)),
            frost(
                "map",
                Some(Disambiguator::Global),
                Some(global_entry("map"))
            ),
            // A standard library module whose documentation the set lacks.
            frost("std.math.floor", None, None),
            Link::Url {
                url: "https://example.com".to_string()
            },
        ]
    );
}

#[test]
fn a_link_has_its_target_wherever_text_is() {
    let more = r"## Links in [`double`]

- [`double`]

  1. [`double`]

| [`double`] |
| --- |
| [`double`] |

*[`double`]* and **_[`double`]_**.

## `shape` {.type}

A shape, as [`double`].

### Area of [`double`]

#### `shape.area`

Its area, as [`double`].

```frost signature
shape.area()
```

As [`double`].
";
    let set = geometry::set(more);
    let targets: Vec<Option<Target>> = frost_links(geometry_content(&set))
        .into_iter()
        .filter_map(|(path, target)| (path == "double").then_some(target))
        .collect();
    assert_eq!(targets, vec![Some(geometry_entry("double")); 11]);
}

#[test]
fn every_target_in_a_set_is_something_it_holds() {
    // With the complete standard library's documentation, no link lacks its target.
    let set = geometry_set_with_stdlib("");
    let mut held: BTreeSet<Target> = set.index().iter().map(IndexRecord::target).collect();
    for (document, content) in set.documents() {
        held.extend(
            section_names(&content.body)
                .into_iter()
                .map(|name| Target::Section {
                    document: document.clone(),
                    name,
                }),
        );
    }
    let mut sections_linked = 0;
    for (document, content) in set.documents() {
        for (path, target) in frost_links(content) {
            let target =
                target.unwrap_or_else(|| panic!("the link to `{path}` in {document} has a target"));
            assert!(
                held.contains(&target),
                "the link to `{path}` in {document} points to {target}, which the set holds"
            );
            sections_linked += usize::from(matches!(target, Target::Section { .. }));
        }
    }
    assert!(
        sections_linked > 0,
        "the documents hold links to sections to check"
    );
}

#[test]
fn a_set_with_an_ambiguous_link_fails() {
    let more = r"## `double` {.type}

What doubling gives.

## Links

To [`double`].
";
    let failures = failures(DocSet::build(
        &DocSetInput::new().with_extension(geometry::docs(more)),
    ));
    let problems: Vec<&Problem> = failures.iter().map(|failure| &failure.problem).collect();
    assert!(
        matches!(
            problems.as_slice(),
            [Problem::AmbiguousLink { path, .. }] if path == "double"
        ),
        "the set fails on the ambiguous link alone: {problems:?}"
    );
}

// -- Kinds --

/// Entries for the extension's constant and namespace, and a type the module's functions might return.
const MORE_ITEMS: &str = r"## `full_turn`

The degrees in a full turn.

## `units` {.namespace}

Units of measure.

## `shape` {.type}

A kind of value, not in the module.

### `shape.area`

Its area.

```frost signature
shape.area()
```
";

/// The kind of item `record` records an entry of; `None` for a document or a type.
fn recorded_kind(record: &IndexRecord) -> Option<ItemKind> {
    match record {
        IndexRecord::Entry { item_kind, .. } => Some(*item_kind),
        IndexRecord::Document { .. } | IndexRecord::Type { .. } => None,
    }
}

/// The path and the kind of each entry in `blocks`, at any depth, in the order written.
fn entry_kinds(blocks: &[Block]) -> Vec<(String, ItemKind)> {
    blocks
        .iter()
        .flat_map(|block| match block {
            Block::Entry {
                path, item_kind, ..
            } => vec![(path.clone(), *item_kind)],
            Block::Type { body, .. } => entry_kinds(body),
            Block::Section { content, .. } => entry_kinds(content),
            _ => Vec::new(),
        })
        .collect()
}

/// Asserts that `set` records each target of `cases` with its kind, `None` for a document or a type,
/// and that every entry's record holds the kind its block holds.
fn assert_recorded_kinds(
    set: &DocSet,
    cases: impl IntoIterator<Item = (Target, Option<ItemKind>)>,
) {
    for (target, kind) in cases {
        let record = set
            .index()
            .iter()
            .find(|record| record.target() == target)
            .unwrap_or_else(|| panic!("the set records {target}"));
        assert_eq!(
            recorded_kind(record),
            kind,
            "the item kind recorded for {target}"
        );
    }
    let recorded: Vec<(String, ItemKind)> = set
        .index()
        .iter()
        .filter_map(|record| match record {
            IndexRecord::Entry {
                path, item_kind, ..
            } => Some((path.clone(), *item_kind)),
            _ => None,
        })
        .collect();
    let written: Vec<(String, ItemKind)> = set
        .documents()
        .flat_map(|(_, content)| entry_kinds(&content.body))
        .collect();
    assert_eq!(
        recorded, written,
        "each entry's record holds the kind its block holds"
    );
}

#[test]
fn the_index_records_the_kind_each_entry_s_markdown_says() {
    let set = geometry::set(MORE_ITEMS);
    let pen = Target::Type {
        document: geometry_document(),
        name: "pen".to_string(),
    };
    assert_recorded_kinds(
        &set,
        [
            (geometry_entry("double"), Some(ItemKind::Function)),
            (geometry_entry("full_turn"), Some(ItemKind::Constant)),
            // An Opaque is a constant: neither called nor a namespace.
            (geometry_entry("origin"), Some(ItemKind::Constant)),
            (geometry_entry("units"), Some(ItemKind::Namespace)),
            (geometry_entry("units.half"), Some(ItemKind::Function)),
            // A member of a type named like a namespace Map of the module, as a bundle it holds.
            (geometry_entry("pen.ink"), Some(ItemKind::Function)),
            // A member of a type the module does not hold, which names no item, is a Function all the same.
            (geometry_entry("shape.area"), Some(ItemKind::Function)),
            (pen, None),
            (
                Target::Document {
                    document: geometry_document(),
                },
                None,
            ),
            (global_entry("map"), Some(ItemKind::Function)),
        ],
    );
}

#[test]
fn a_set_records_the_kinds_of_standard_library_and_extension_entries() {
    let set = geometry_set_with_stdlib(MORE_ITEMS);
    let floor = Target::Entry {
        document: DocumentId::Module {
            path: "std.math".to_string(),
        },
        path: "floor".to_string(),
    };
    assert_recorded_kinds(
        &set,
        [
            (floor, Some(ItemKind::Function)),
            (global_entry("map"), Some(ItemKind::Function)),
            (geometry_entry("double"), Some(ItemKind::Function)),
            (geometry_entry("full_turn"), Some(ItemKind::Constant)),
            (geometry_entry("units"), Some(ItemKind::Namespace)),
        ],
    );
}

/// The documentation of `ext.survey`: its own document, and one for its namespace `units`,
/// documenting a Function, `units.convert`, and a namespace, `units.metric`.
fn survey_docs() -> ModuleMarkdown {
    let own = MarkdownSource::new(
        "survey",
        "the survey docs",
        r"# Survey

Measuring land.
",
    );
    let units = MarkdownSource::new(
        "survey.units",
        "the units docs",
        r"# Units

Units of measure.

## `units.convert`

Converts a measure.

```frost signature
units.convert(n)
```

## `units.metric` {.namespace}

The metric units.
",
    );
    ModuleMarkdown::new(own).with_namespace(units)
}

#[test]
fn the_index_records_the_kinds_of_entries_in_a_namespace_document() {
    let set =
        DocSet::build(&DocSetInput::new().with_extension(survey_docs())).expect("the set builds");
    let units = DocumentId::Namespace {
        module: "ext.survey".to_string(),
        namespace: "units".to_string(),
    };
    let entry = |path: &str| Target::Entry {
        document: units.clone(),
        path: path.to_string(),
    };
    assert_recorded_kinds(
        &set,
        [
            (entry("units.convert"), Some(ItemKind::Function)),
            (entry("units.metric"), Some(ItemKind::Namespace)),
            (
                Target::Document {
                    document: units.clone(),
                },
                None,
            ),
        ],
    );
}

// -- The index --

#[test]
fn the_index_records_each_document_in_reading_order_then_what_it_documents() {
    let set = geometry::set(MORE_ITEMS);
    let documents: Vec<&DocumentId> = set.documents().map(|(document, _)| document).collect();
    let indexed_documents: Vec<&DocumentId> = set
        .index()
        .iter()
        .filter_map(|record| match record {
            IndexRecord::Document { document } => Some(document),
            _ => None,
        })
        .collect();
    assert_eq!(
        indexed_documents, documents,
        "the index holds each document, in reading order"
    );
    let targets: BTreeSet<Target> = set.index().iter().map(IndexRecord::target).collect();
    assert_eq!(
        targets.len(),
        set.index().len(),
        "the index records each target once"
    );

    let own = Target::Document {
        document: geometry_document(),
    };
    let start = set
        .index()
        .iter()
        .position(|record| record.target() == own)
        .expect("the extension's document is indexed");
    let geometry: Vec<Target> = set.index()[start + 1..]
        .iter()
        .map(IndexRecord::target)
        .take_while(|target| target.document() == &geometry_document())
        .collect();
    let of_type = |name: &str| Target::Type {
        document: geometry_document(),
        name: name.to_string(),
    };
    assert_eq!(
        geometry,
        [
            geometry_entry("double"),
            geometry_entry("units.half"),
            geometry_entry("origin"),
            of_type("pen"),
            geometry_entry("pen.ink"),
            geometry_entry("full_turn"),
            geometry_entry("units"),
            of_type("shape"),
            geometry_entry("shape.area"),
        ],
        "after its document, each entry and type in the order written, a type's members after it"
    );
}

// -- References --

#[test]
fn a_set_gives_each_target_with_what_links_to_it() {
    let uses = MarkdownSource::new(
        "uses",
        "the uses docs",
        r"# Uses

Uses [`ext.geometry.double`].

## `twice`

Like [`ext.geometry.double`], see [`ext.geometry`].
",
    );
    let input = DocSetInput::new()
        .with_extension(geometry::docs(""))
        .with_extension(ModuleMarkdown::new(uses));
    let set = DocSet::build(&input).expect("every link resolves");
    let references = set.references();
    let uses = DocumentId::Module {
        path: "ext.uses".to_string(),
    };
    let twice = Target::Entry {
        document: uses.clone(),
        path: "twice".to_string(),
    };
    let referencing = |target: &Target| {
        references
            .referenced_by(target)
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        referencing(&geometry_entry("double")),
        [Target::Document { document: uses }, twice.clone()],
        "`double` is linked to from the summary of `uses`, under no entry, and from its entry `twice`"
    );
    assert_eq!(
        referencing(&geometry_entry("units.half")),
        [geometry_entry("double")],
        "`units.half` is linked to from the entry `double`"
    );
    assert_eq!(
        referencing(&Target::Document {
            document: geometry_document()
        }),
        [twice],
        "the extension's document is linked to from the entry `twice`"
    );
    let into_extensions: Vec<&Target> = references
        .iter()
        .map(|(target, _)| target)
        .filter(|target| {
            target
                .document()
                .module()
                .is_some_and(|module| module.starts_with("ext."))
        })
        .collect();
    assert_eq!(
        into_extensions.len(),
        3,
        "nothing else in the extensions is linked to: {into_extensions:?}"
    );
}

#[test]
fn the_references_are_those_the_links_make() {
    let set = geometry::set(LINKS);
    let from_links: BTreeSet<(Target, DocumentId)> = set
        .documents()
        .flat_map(|(document, content)| {
            frost_links(content)
                .into_iter()
                .filter_map(move |(_, target)| Some((target?, document.clone())))
        })
        .collect();
    let from_references: BTreeSet<(Target, DocumentId)> = set
        .references()
        .iter()
        .flat_map(|(target, referrers)| {
            referrers
                .iter()
                .map(|referrer| (target.clone(), referrer.document().clone()))
        })
        .collect();
    assert_eq!(
        from_references, from_links,
        "each target linked to is referenced from each document linking to it, and nothing else is"
    );
    let referencing: Vec<&Target> = set
        .references()
        .referenced_by(&geometry_entry("units.half"))
        .collect();
    assert_eq!(
        referencing,
        [&geometry_entry("double")],
        "`units.half` is linked to from the entry `double`"
    );
    let double: Vec<&Target> = set
        .references()
        .referenced_by(&geometry_entry("double"))
        .collect();
    assert_eq!(
        double,
        [&Target::Document {
            document: geometry_document()
        }],
        "`double` is linked to from the extension's document, under no entry or type"
    );
}

#[test]
fn links_in_an_entry_and_a_type_of_one_name_are_two_referrers() {
    // The entry `double` links to `units.half` in its summary; so does the type `double`.
    let more = r"## `double` {.type}

What doubling gives, halved by [`units.half`].
";
    let set = geometry::set(more);
    let referencing: Vec<&Target> = set
        .references()
        .referenced_by(&geometry_entry("units.half"))
        .collect();
    assert_eq!(
        referencing,
        [
            &geometry_entry("double"),
            &Target::Type {
                document: geometry_document(),
                name: "double".to_string(),
            },
        ],
        "the entry `double` and the type `double` each refer to `units.half`"
    );
}

#[test]
fn a_link_in_the_body_of_an_entry_or_a_type_is_referred_to_by_it() {
    // After each summary, one link directly in the body and one in a section of it.
    let more = r"## `full_turn`

The degrees in a full turn.

As [`double`] gives from a half.

### Parts

- From [`origin`].

## `shape` {.type}

A kind of value.

Drawn with [`pen`].

### Drawing

In [`pen.ink`].
";
    let set = geometry::set(more);
    let of_type = |name: &str| Target::Type {
        document: geometry_document(),
        name: name.to_string(),
    };
    let cases = [
        (geometry_entry("double"), geometry_entry("full_turn")),
        (geometry_entry("origin"), geometry_entry("full_turn")),
        (of_type("pen"), of_type("shape")),
        (geometry_entry("pen.ink"), of_type("shape")),
    ];
    for (target, referrer) in cases {
        let referencing: Vec<&Target> = set.references().referenced_by(&target).collect();
        assert_eq!(
            referencing,
            [&referrer],
            "{target} is linked to from the body of {referrer}"
        );
    }
}

#[test]
fn a_link_in_a_type_s_member_is_referred_to_by_the_member_not_the_type() {
    // The type `pen` links to `double` in its own summary; its member `pen.ink` links to `units.half`.
    let markdown = r"# Geometry

Shapes and their measures.

## `double`

Twice a number.

## `units.half`

Half a number.

## `pen` {.type}

A pen, whose ink doubles as [`double`] does.

### `pen.ink`

The pen's ink, halved by [`units.half`].

```frost signature
pen.ink()
```
";
    let docs = ModuleMarkdown::new(MarkdownSource::new("geometry", geometry::ORIGIN, markdown));
    let set = DocSet::build(&DocSetInput::new().with_extension(docs))
        .expect("the set builds, every link resolving");
    let pen = Target::Type {
        document: geometry_document(),
        name: "pen".to_string(),
    };
    let referring_to_double: Vec<&Target> = set
        .references()
        .referenced_by(&geometry_entry("double"))
        .collect();
    assert_eq!(
        referring_to_double,
        [&pen],
        "the link in the type `pen`'s own summary is referred to by the type"
    );
    let referring_to_half: Vec<&Target> = set
        .references()
        .referenced_by(&geometry_entry("units.half"))
        .collect();
    assert_eq!(
        referring_to_half,
        [&geometry_entry("pen.ink")],
        "the link in the member `pen.ink` is referred to by the member, not the type `pen` enclosing it"
    );
}
