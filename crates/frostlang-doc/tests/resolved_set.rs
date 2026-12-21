//! A `DocSet` as the checked, resolved form: its links carrying their targets, its index of what it documents, and lookups.

use std::collections::BTreeSet;

use frostlang::{Extension, ImporterBuilder, MarkdownSource, Value, frost_fn};
use frostlang_doc::{
    Block, Disambiguator, DocSet, Document, DocumentId, IndexRecord, Inline, ItemKind, LinkTarget,
    PageFamily, Problem, Resolution, ResolvedLink, Target,
};

use crate::geometry::{self, failures};
use crate::helpers::page;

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

/// A set of the core's documentation and the extension, without `extra` and without the standard library,
/// documented with `more`.
fn configured(more: &str) -> DocSet {
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(geometry::docs(more)))
        .expect("an empty importer accepts any extension")
        .build();
    DocSet::from_importer(&importer).expect("the set assembles, every link resolving")
}

/// One Frost link of a resolved document: its path and disambiguator as written, and its target.
type FrostLink = (String, Option<Disambiguator>, Option<Target>);

/// Each Frost link of `content` to an entry, a type, or a document, in the order written.
fn frost_links(content: &Document<ResolvedLink>) -> Vec<FrostLink> {
    let mut links = Vec::new();
    // Mapping visits every link in order; the mapped document itself is not wanted.
    content.clone().map_links(|link| {
        if let ResolvedLink::Frost {
            path,
            disambiguator,
            target,
        } = link
        {
            links.push((path, disambiguator, target));
        }
    });
    links
}

/// One link to a section of a resolved document: its path and section's name as written, and its target.
type SectionLink = (String, String, Option<Target>);

/// Each link of `content` to a section, in the order written.
fn section_links(content: &Document<ResolvedLink>) -> Vec<SectionLink> {
    let mut links = Vec::new();
    content.clone().map_links(|link| {
        if let ResolvedLink::Section {
            path,
            section,
            target,
        } = link
        {
            links.push((path, section, target));
        }
    });
    links
}

/// The content of the extension's document in `set`.
fn geometry_content(set: &DocSet) -> &Document<ResolvedLink> {
    set.document(&geometry_document())
        .expect("the extension's document is the set's")
}

// -- Resolved links --

/// Links to what the configuration provides, to the core, and to what it leaves out.
const LINKS: &str = r"## Links

To [`double`], [`type@pen`], [`ext.geometry`], [`lang.overview`], [`global@map`],
[`std.math.floor`], [`ext.missing.thing`], and [a site](https://example.com).
";

#[test]
fn each_frost_link_carries_its_target_or_is_unavailable() {
    let set = configured(LINKS);
    let found = |target: Target| Some(target);
    let expected: Vec<FrostLink> = vec![
        // From the summary of `double`.
        (
            "units.half".to_string(),
            None,
            found(geometry_entry("units.half")),
        ),
        ("double".to_string(), None, found(geometry_entry("double"))),
        (
            "pen".to_string(),
            Some(Disambiguator::Type),
            found(Target::Type {
                document: geometry_document(),
                name: "pen".to_string(),
            }),
        ),
        (
            "ext.geometry".to_string(),
            None,
            found(Target::Document {
                document: geometry_document(),
            }),
        ),
        (
            "lang.overview".to_string(),
            None,
            found(Target::Document {
                document: page(PageFamily::Language, "overview"),
            }),
        ),
        (
            "map".to_string(),
            Some(Disambiguator::Global),
            found(global_entry("map")),
        ),
        // A standard library module and an extension the configuration lacks.
        ("std.math.floor".to_string(), None, None),
        ("ext.missing.thing".to_string(), None, None),
    ];
    assert_eq!(
        frost_links(geometry_content(&set)),
        expected,
        "each Frost link holds its path and disambiguator as written, with its target, or none where unavailable"
    );
}

#[test]
fn a_url_link_stays_a_url() {
    let set = configured(LINKS);
    let mut urls = Vec::new();
    geometry_content(&set).clone().map_links(|link| {
        if let ResolvedLink::Url { url } = link {
            urls.push(url);
        }
    });
    assert_eq!(urls, ["https://example.com"]);
}

#[test]
fn every_link_of_every_document_carries_what_resolving_it_gives() {
    for set in [
        configured(LINKS),
        DocSet::complete(&[geometry::docs("")]).expect("every link resolves"),
    ] {
        // What the set's own link resolves to, `None` where unavailable.
        let expected =
            |resolution: Resolution, written: &str, document: &DocumentId| match resolution {
                Resolution::Found(target) => Some(target),
                Resolution::Unavailable => None,
                failing => panic!("the link to `{written}` in {document} fails: {failing:?}"),
            };
        let (mut checked, mut checked_sections) = (0, 0);
        for (document, content) in set.documents() {
            for (path, disambiguator, target) in frost_links(content) {
                let resolution = set.resolve_link(&document, disambiguator, &path);
                assert_eq!(
                    target,
                    expected(resolution, &path, &document),
                    "the link to `{path}` in {document}"
                );
                checked += 1;
            }
            for (path, section, target) in section_links(content) {
                let written = format!("{path}#{section}");
                let resolution = set.resolve_section_link(&document, &path, &section);
                assert_eq!(
                    target,
                    expected(resolution, &written, &document),
                    "the link to `{written}` in {document}"
                );
                checked_sections += 1;
            }
        }
        assert!(checked > 0, "the documents hold links to check");
        assert!(
            checked_sections > 0,
            "the documents hold links to sections to check"
        );
    }
}

#[test]
fn a_set_with_an_ambiguous_link_fails() {
    let more = r"## `double` {.type}

What doubling gives.

## Links

To [`double`].
";
    let importer = ImporterBuilder::new()
        .with_extension(geometry::extension(false).with_docs(geometry::docs(more)))
        .expect("an empty importer accepts any extension")
        .build();
    let assembled = [
        (
            "from an importer",
            failures(DocSet::from_importer(&importer)),
        ),
        (
            "complete",
            failures(DocSet::complete(&[geometry::docs(more)])),
        ),
    ];
    for (how, failures) in assembled {
        let problems: Vec<&Problem> = failures.iter().map(|failure| &failure.problem).collect();
        assert!(
            matches!(
                problems.as_slice(),
                [Problem::AmbiguousLink { path, .. }] if path == "double"
            ),
            "a set assembled {how} fails on the ambiguous link alone: {problems:?}"
        );
    }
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

/// Asserts that `set` records each target of `cases` with its kind, `None` for a document or a type.
fn assert_recorded_kinds(
    set: &DocSet,
    cases: impl IntoIterator<Item = (Target, Option<ItemKind>)>,
) {
    for (target, kind) in cases {
        let record = set
            .record(&target)
            .unwrap_or_else(|| panic!("the set records {target}"));
        assert_eq!(record.target(), target, "the record is of {target}");
        assert_eq!(
            recorded_kind(record),
            kind,
            "the item kind recorded for {target}"
        );
    }
}

#[test]
fn the_index_records_the_kind_each_entry_s_markdown_says() {
    let set = configured(MORE_ITEMS);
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
fn the_index_records_the_markdown_s_kind_even_where_the_live_item_disagrees() {
    // `units` is a Map, but its entry lacks `{.namespace}`: checking fails it, but a set is built unchecked for kinds,
    // and its index and its entry block agree on the kind the Markdown says.
    let set = configured(
        r"## `units`

Units of measure.
",
    );
    let units = geometry_entry("units");
    assert_recorded_kinds(&set, [(units.clone(), Some(ItemKind::Constant))]);
    assert!(
        matches!(
            set.block(&units),
            Some(Block::Entry {
                item_kind: ItemKind::Constant,
                ..
            })
        ),
        "the entry block holds the kind its index record holds: {:?}",
        set.block(&units)
    );
}

#[test]
fn a_complete_set_records_the_kinds_of_every_module_s_entries_extensions_included() {
    let set = DocSet::complete(&[geometry::docs(MORE_ITEMS)]).expect("every link resolves");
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
            // Known only by its documentation, which says its kinds all the same.
            (geometry_entry("double"), Some(ItemKind::Function)),
            (geometry_entry("full_turn"), Some(ItemKind::Constant)),
            (geometry_entry("units"), Some(ItemKind::Namespace)),
        ],
    );
}

#[frost_fn]
fn convert(n: i64) -> i64 {
    n
}

/// `ext.survey`, whose namespace `units` holds a Function, `units.convert`, and a namespace Map, `units.metric`.
fn survey() -> Extension {
    Extension::builder("survey")
        .module("units", |units| {
            units
                .function(convert_frost())
                .module("metric", |metric| metric.value("meter", Value::Int(1)))
        })
        .build()
}

/// The documentation of `ext.survey`: its own document, and one for `units` documenting both its items.
fn survey_docs() -> Vec<MarkdownSource> {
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
    vec![own, units]
}

#[test]
fn the_index_records_the_kinds_of_entries_in_a_namespace_document() {
    let importer = ImporterBuilder::new()
        .with_extension(survey().with_docs(survey_docs()))
        .expect("an empty importer accepts any extension")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles");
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
    let set = configured(MORE_ITEMS);
    let documents: Vec<DocumentId> = set.documents().map(|(document, _)| document).collect();
    let indexed_documents: Vec<DocumentId> = set
        .index()
        .iter()
        .filter_map(|record| match record {
            IndexRecord::Document { document } => Some(document.clone()),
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

// -- Lookup --

#[test]
fn lookup_resolves_an_absolute_path_from_no_document() {
    let set = configured("");
    let cases = [
        (
            "ext.geometry",
            Resolution::Found(Target::Document {
                document: geometry_document(),
            }),
        ),
        (
            "ext.geometry.double",
            Resolution::Found(geometry_entry("double")),
        ),
        (
            "type@ext.geometry.pen",
            Resolution::Found(Target::Type {
                document: geometry_document(),
                name: "pen".to_string(),
            }),
        ),
        ("map", Resolution::Found(global_entry("map"))),
        (
            "lang.overview",
            Resolution::Found(Target::Document {
                document: page(PageFamily::Language, "overview"),
            }),
        ),
        // A path relative to a module names nothing from no document.
        ("double", Resolution::Broken),
        ("ext.missing", Resolution::Unavailable),
        ("kind@map", Resolution::Broken),
    ];
    for (path, resolution) in cases {
        assert_eq!(set.lookup(path), resolution, "`{path}`");
    }
}

#[test]
fn a_target_s_block_and_document_are_found() {
    let set = configured("");
    let Some(Block::Entry { path, summary, .. }) = set.block(&geometry_entry("double")) else {
        panic!("`double` is an entry");
    };
    assert_eq!(path, "double");
    assert_eq!(
        summary.first(),
        Some(&Inline::Text {
            text: "Twice a number, as ".to_string()
        }),
        "the entry's summary is its own"
    );

    let pen = Target::Type {
        document: geometry_document(),
        name: "pen".to_string(),
    };
    assert!(
        matches!(set.block(&pen), Some(Block::Type { name, .. }) if name == "pen"),
        "`pen` is a type"
    );
    assert!(
        matches!(set.block(&geometry_entry("pen.ink")), Some(Block::Entry { path, .. }) if path == "pen.ink"),
        "a type's member is found within it"
    );

    let own = Target::Document {
        document: geometry_document(),
    };
    assert_eq!(set.block(&own), None, "a document is no block");
    assert_eq!(
        set.document(own.document())
            .map(|content| content.title.as_str()),
        Some("Geometry")
    );

    let missing = geometry_entry("missing");
    assert_eq!(set.block(&missing), None);
    assert_eq!(set.record(&missing), None);
    assert_eq!(
        set.block(&Target::Type {
            document: geometry_document(),
            name: "double".to_string(),
        }),
        None,
        "an entry is not found as a type of its name"
    );
}

// -- References --

#[test]
fn the_references_are_those_the_links_make() {
    let set = configured(LINKS);
    let from_links: BTreeSet<(Target, DocumentId)> = set
        .documents()
        .flat_map(|(document, content)| {
            let item_targets = frost_links(content)
                .into_iter()
                .map(|(_, _, target)| target);
            let section_targets = section_links(content)
                .into_iter()
                .map(|(_, _, target)| target);
            item_targets
                .chain(section_targets)
                .filter_map(move |target| Some((target?, document.clone())))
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
    let set = configured(more);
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
    let importer = ImporterBuilder::new()
        .with_extension(
            geometry::extension(false).with_docs(vec![MarkdownSource::new(
                "geometry",
                geometry::ORIGIN,
                markdown,
            )]),
        )
        .expect("an empty importer accepts any extension")
        .build();
    let set = DocSet::from_importer(&importer).expect("the set assembles, every link resolving");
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

// -- Mapping links --

#[test]
fn mapping_links_keeps_the_document_s_shape_and_visits_each_link_in_order() {
    let markdown = r"# Title

See [`a`].

## Section [`b`]

- [`c`] and *[`d`]*

| [`e`] |
| --- |
| [`f`] |

## `entry`

To [`g`](https://example.com/g).
";
    let document = Document::read_module(&MarkdownSource::new("fixture", "a test", markdown))
        .expect("the module reads");
    let mut visited = Vec::new();
    let mapped = document.clone().map_links(|link| {
        visited.push(link.clone());
        link
    });
    assert_eq!(
        mapped, document,
        "mapping each link to itself changes nothing"
    );
    let written: Vec<String> = visited
        .iter()
        .map(|link| match link {
            LinkTarget::Frost { path, .. } => path.clone(),
            LinkTarget::Section { path, section } => format!("{path}#{section}"),
            LinkTarget::Url { url } => url.clone(),
        })
        .collect();
    assert_eq!(
        written,
        ["a", "b", "c", "d", "e", "f", "https://example.com/g"],
        "each link is visited once, in the order written"
    );
}
