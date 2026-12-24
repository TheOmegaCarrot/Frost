//! A whole set of documentation, well-formed, its links resolved among its documents.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use frostlang::DocSetInput;
use serde::{Serialize, Serializer};

use crate::assembly::{Assembly, LinkTable};
use crate::documents::{DocumentedModule, Documents};
use crate::failure::DocError;
use crate::ir::{as_nullable, split_section};
use crate::place::{DocumentId, Target};
use crate::resolve::{Resolution, Resolver, scope_of};
use crate::{Block, Disambiguator, Document, ItemKind, LinkTarget, ResolvedLink};

/// The documentation of a program, well-formed, with every Frost link resolved: ready for a backend.
///
/// [`build`](Self::build) makes one from a [`DocSetInput`]:
/// the globals and the pages about the language, and whatever else the input holds,
/// such as standard library modules, extensions, host components, and a host's own pages.
/// Each link of its documents is a [`ResolvedLink`], naming its [`Target`] or marked unavailable;
/// [`index`](Self::index) lists what the set documents, and [`references`](Self::references) what links to each target;
/// [`lookup`](Self::lookup) finds what a path names, as a reader asking for documentation by name writes it.
///
/// Its Frost form, through [`frostlang::to_value`], is a Map:
///
/// - `documents`: each document in [reading order](Self::documents), as `{document, content}`:
///   its [`DocumentId`] and its [`Document`].
/// - `index`: each [`IndexRecord`], in the [order of the index](Self::index).
/// - `references`: the Frost form of its [`References`].
#[derive(Clone, Debug)]
pub struct DocSet {
    documents: Documents<ResolvedLink>,
    resolver: Resolver,
    index: Vec<IndexRecord>,
    // Each record's position in `index`, by its target.
    positions: BTreeMap<Target, usize>,
    references: References,
}

/// The documentation that Frost links point to: for each target, the targets whose documentation links to it.
///
/// A link's referrer is the innermost entry or type holding it ([`Target::Entry`] or [`Target::Type`]),
/// or, for a link under neither, the document holding it ([`Target::Document`]).
/// Each referrer counts once, however many of its links point to the target.
///
/// Its Frost form is an Array of `{target, referenced_by}`, in the order of [`iter`](Self::iter),
/// `referenced_by` an Array of the referrers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct References(BTreeMap<Target, BTreeSet<Target>>);

impl References {
    /// The referrers of `target`, in order.
    pub fn referenced_by(&self, target: &Target) -> impl Iterator<Item = &Target> {
        self.0.get(target).into_iter().flatten()
    }

    /// Each target linked to, in order, with its referrers.
    pub fn iter(&self) -> impl Iterator<Item = (&Target, &BTreeSet<Target>)> {
        self.0.iter()
    }

    fn add(&mut self, target: Target, referrer: Target) {
        self.0.entry(target).or_default().insert(referrer);
    }
}

impl Serialize for References {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Referenced<'a> {
            target: &'a Target,
            referenced_by: &'a BTreeSet<Target>,
        }
        serializer.collect_seq(self.iter().map(|(target, referenced_by)| Referenced {
            target,
            referenced_by,
        }))
    }
}

/// What a [`DocSet`] records of one thing it documents: a document, an entry, or a type.
///
/// Its Frost form is a Map, `{target, item_kind}`: the Frost form of its [`target`](Self::target),
/// and an entry's [`ItemKind`], Null for a document or a type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexRecord {
    /// A document.
    Document {
        /// The document.
        document: DocumentId,
    },
    /// An entry.
    Entry {
        /// The document holding the entry.
        document: DocumentId,
        /// The entry's path, as its heading writes it.
        path: String,
        /// The kind of item the entry documents.
        item_kind: ItemKind,
    },
    /// A type.
    Type {
        /// The document holding the type.
        document: DocumentId,
        /// The type's name.
        name: String,
    },
}

impl IndexRecord {
    /// What the record is of, as a link's target names it.
    pub fn target(&self) -> Target {
        match self {
            Self::Document { document } => Target::Document {
                document: document.clone(),
            },
            Self::Entry { document, path, .. } => Target::Entry {
                document: document.clone(),
                path: path.clone(),
            },
            Self::Type { document, name } => Target::Type {
                document: document.clone(),
                name: name.clone(),
            },
        }
    }

    /// The kind of item an entry documents; `None` for a document or a type.
    fn item_kind(&self) -> Option<ItemKind> {
        match self {
            Self::Entry { item_kind, .. } => Some(*item_kind),
            Self::Document { .. } | Self::Type { .. } => None,
        }
    }
}

impl Serialize for IndexRecord {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // One shape for every record, so that a script reads any record's `target` and `item_kind` alike.
        #[derive(Serialize)]
        struct Record {
            target: Target,
            #[serde(serialize_with = "as_nullable")]
            item_kind: Option<ItemKind>,
        }
        Record {
            target: self.target(),
            item_kind: self.item_kind(),
        }
        .serialize(serializer)
    }
}

impl DocSet {
    /// Builds the set from `input`, reading each document and resolving each Frost link.
    /// It never looks at a live module and runs no example: the checks do (see [Checking](crate#checking)).
    ///
    /// Fails, with every failure found, where:
    ///
    /// - A document cannot be read ([`Problem::Unreadable`](crate::Problem::Unreadable)).
    /// - A module is misnamed ([`MisnamedModule`](crate::Problem::MisnamedModule)) or given twice ([`DuplicateDocument`](crate::Problem::DuplicateDocument)).
    /// - A namespace's document is misnamed ([`MisnamedDocument`](crate::Problem::MisnamedDocument)) or given twice ([`DuplicateDocument`](crate::Problem::DuplicateDocument)).
    /// - An entry is in the wrong one of its module's documents ([`MisplacedEntry`](crate::Problem::MisplacedEntry)),
    ///   an entry or a type is documented twice among them ([`DocumentedTwice`](crate::Problem::DocumentedTwice)),
    ///   or an entry has the path of a namespace with a document of its own ([`EntryForDocumentedNamespace`](crate::Problem::EntryForDocumentedNamespace)).
    /// - A page breaks the rules for a page's name, below ([`MisnamedPage`](crate::Problem::MisnamedPage),
    ///   [`DuplicatePage`](crate::Problem::DuplicatePage), [`MisplacedPage`](crate::Problem::MisplacedPage)).
    /// - A Frost link resolves to nothing or to several things ([`BrokenLink`](crate::Problem::BrokenLink),
    ///   [`AmbiguousLink`](crate::Problem::AmbiguousLink), [`BrokenSectionLink`](crate::Problem::BrokenSectionLink),
    ///   [`UnknownSection`](crate::Problem::UnknownSection)),
    ///   except a link into a standard library module that exists, whose documentation the set lacks:
    ///   it is [`Unavailable`](Resolution::Unavailable), having no target, and renders as its text.
    ///   So a set holding an extension's documentation holds that of every extension it links into.
    ///
    /// The pages of each family, the host's and the core's alike, are named by these rules:
    ///
    /// - A name is one or more segments separated by `.`, each identifier-like, as `running` or `running.arguments`.
    /// - No two pages of a family share a name.
    /// - A page whose name has a `.` is under the page named by what comes before its last `.`, its parent, as `running` for `running.arguments`.
    ///   It comes just after its parent or another page under its parent, so a family's pages read as a tree, each page before those under it.
    pub fn build(input: &DocSetInput) -> Result<Self, DocError> {
        let (assembly, links) = assemble(input)?;
        let index = build_index(&assembly);
        let positions = positions_by_target(&index);
        Ok(Self {
            documents: resolve_documents(assembly.documents, &links.by_document),
            resolver: assembly.resolver,
            index,
            positions,
            references: links.references,
        })
    }

    /// The globals' documentation.
    pub fn globals(&self) -> &Document<ResolvedLink> {
        &self.documents.globals
    }

    /// The pages of the introduction to the language, in reading order, linked to as `intro.<name>`.
    pub fn introduction(&self) -> &[Document<ResolvedLink>] {
        &self.documents.introduction
    }

    /// The pages of the language's reference, in reading order, linked to as `lang.<name>`.
    pub fn language(&self) -> &[Document<ResolvedLink>] {
        &self.documents.language
    }

    /// The host's own pages, in reading order, linked to as `host.<name>`.
    pub fn host_pages(&self) -> &[Document<ResolvedLink>] {
        &self.documents.host
    }

    /// Each module's documentation, with the path a script imports it by, in path order.
    pub fn modules(&self) -> impl Iterator<Item = (&str, &DocumentedModule<ResolvedLink>)> {
        self.documents
            .modules
            .iter()
            .map(|(path, module)| (path.as_str(), module))
    }

    /// Each document of the set with its content, in reading order:
    /// the globals; the introduction's pages, then the reference's, then the host's, each in reading order;
    /// then each module, in path order, its own document followed by its namespaces' in path order.
    pub fn documents(&self) -> impl Iterator<Item = (DocumentId, &Document<ResolvedLink>)> {
        self.documents.iter()
    }

    /// The content of `document`, if it is one of the set's.
    pub fn document(&self, document: &DocumentId) -> Option<&Document<ResolvedLink>> {
        self.documents.get(document)
    }

    /// The [`Block::Entry`], [`Block::Type`], or [`Block::Section`] that `target` names, if the set holds it.
    /// `None` for a [`Target::Document`], whose content [`document`](Self::document) gives.
    pub fn block(&self, target: &Target) -> Option<&Block<ResolvedLink>> {
        let content = self.document(target.document())?;
        match target {
            Target::Document { .. } => None,
            Target::Section { name, .. } => section_block(&content.body, name),
            Target::Entry { .. } | Target::Type { .. } => {
                entry_and_type_blocks(target.document(), &content.body)
                    .into_iter()
                    .find_map(|(record, block)| (record.target() == *target).then_some(block))
            }
        }
    }

    /// Everything the set documents: each document, in reading order, followed by its entries and types in the order written,
    /// a type's members after it.
    pub fn index(&self) -> &[IndexRecord] {
        &self.index
    }

    /// The set's record of `target`, if it is a document, an entry, or a type the set holds.
    pub fn record(&self, target: &Target) -> Option<&IndexRecord> {
        self.positions
            .get(target)
            .map(|&position| &self.index[position])
    }

    /// Each target that Frost links in the set point to, with what links to it.
    pub fn references(&self) -> &References {
        &self.references
    }

    /// What the Frost link to `path`, written in `from`, points to.
    ///
    /// A path names, first, something documented in the module `from` documents, or in the globals for the globals' document:
    /// an entry or type, as `seed` or `rng.int`, or a namespace with a document of its own, as `json`.
    /// Failing that, it names one of:
    /// a global, as `map`;
    /// a module, as `std.random`, or something documented within it, as `std.random.seed`;
    /// or a page, as `intro.welcome`, `lang.overview`, or a host's page, `host.frost` (see [`PageFamily::prefix`](crate::PageFamily::prefix)).
    ///
    /// A path naming several things at the first of those steps that finds any is [`Resolution::Ambiguous`],
    /// as an entry and a type of one name in a module are.
    /// A [`Disambiguator`] beginning the path keeps, at each step, only what it admits:
    /// `type@` types, and `item@` everything else, so the first step finding any of those decides;
    /// `global@` looks among the globals alone, ahead of the module's own names, as `global@map`.
    /// A path whose `@` follows no disambiguator is [`Resolution::Broken`].
    ///
    /// A path may end with `#` and a section's name, as `lang.functions#rest-parameters`,
    /// naming that section of the document the rest of the path names (see [`resolve_section_link`](Self::resolve_section_link)).
    /// Such a path with a disambiguator is [`Resolution::Broken`].
    ///
    /// This takes a path as written; for a link's parts, [`resolve_link`](Self::resolve_link)
    /// and [`resolve_section_link`](Self::resolve_section_link) take them,
    /// and for a path written in no document, [`lookup`](Self::lookup).
    /// The set's own links are already resolved: each [`ResolvedLink`] names its target.
    pub fn resolve(&self, from: &DocumentId, path: &str) -> Resolution {
        self.resolve_written(Some(from), path)
    }

    /// What the Frost link to `path` with `disambiguator`, written in `from`, points to,
    /// as [`resolve`](Self::resolve) gives for the path written with the disambiguator.
    pub fn resolve_link(
        &self,
        from: &DocumentId,
        disambiguator: Option<Disambiguator>,
        path: &str,
    ) -> Resolution {
        self.resolver.resolve_link(from, disambiguator, path)
    }

    /// What the link to the section named `section` (see [`Block::Section`]) of the document at `path`, written in `from`, points to,
    /// as [`resolve`](Self::resolve) gives for `path#section`.
    ///
    /// `path` resolves as [`resolve`](Self::resolve) gives, keeping at each step only documents, as only a document has sections;
    /// so a namespace with a document of its own is found even where a type shares its name.
    /// A `path` naming no document, or a document with no section named `section`, is [`Resolution::Broken`].
    pub fn resolve_section_link(&self, from: &DocumentId, path: &str, section: &str) -> Resolution {
        self.resolver
            .resolve_section_link(from, path, section)
            .into()
    }

    /// What `path` points to, written in no document, as by a reader asking for documentation by name.
    /// It resolves as [`resolve`](Self::resolve) gives from a page:
    /// only an absolute path names anything, as `map`, `std.random.seed`, `lang.overview`, or `lang.functions#rest-parameters`.
    pub fn lookup(&self, path: &str) -> Resolution {
        self.resolve_written(None, path)
    }

    /// What `written`, a path as written and perhaps ending in `#` and a section's name, points to from `from`,
    /// or from no document (resolving as from a page) for `None`.
    /// A path with a `@` naming no disambiguator is [`Resolution::Broken`],
    /// and so is a path to a section with a disambiguator.
    fn resolve_written(&self, from: Option<&DocumentId>, written: &str) -> Resolution {
        let (path, section) = split_section(written);
        let Ok((disambiguator, path)) = Disambiguator::split(path) else {
            return Resolution::Broken;
        };
        let scope = from.and_then(scope_of);
        match (section, disambiguator) {
            (None, _) => self
                .resolver
                .resolve_within(scope.as_ref(), disambiguator, path),
            (Some(section), None) => self
                .resolver
                .resolve_section_within(scope.as_ref(), path, section)
                .into(),
            // A link to a section names its document by a path alone.
            (Some(_), Some(_)) => Resolution::Broken,
        }
    }
}

impl Serialize for DocSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct DocumentForm<'a> {
            document: DocumentId,
            content: &'a Document<ResolvedLink>,
        }
        #[derive(Serialize)]
        struct SetForm<'a> {
            documents: Vec<DocumentForm<'a>>,
            index: &'a [IndexRecord],
            references: &'a References,
        }
        SetForm {
            documents: self
                .documents()
                .map(|(document, content)| DocumentForm { document, content })
                .collect(),
            index: &self.index,
            references: &self.references,
        }
        .serialize(serializer)
    }
}

/// What the Frost links of a set's documents point to, as [`DocumentLinks`](crate::assembly::DocumentLinks) says of one document's.
pub(crate) struct SetLinks {
    /// What links to each target.
    pub(crate) references: References,
    /// Each document's link table.
    pub(crate) by_document: HashMap<DocumentId, LinkTable>,
}

/// `input`'s documents, read and arranged, with what their Frost links point to:
/// what [`DocSet::build`] makes a set of, failing as it fails.
/// Every check runs this first, so a check fails wherever building the set would.
pub(crate) fn assemble(input: &DocSetInput) -> Result<(Assembly, SetLinks), DocError> {
    let assembly = Assembly::new(input)?;
    let mut failures = Vec::new();
    let mut references = References::default();
    let mut by_document = HashMap::new();
    for (document, _) in assembly.documents.iter() {
        let links = assembly.links(&document);
        failures.extend(links.failures);
        for (target, referrer) in links.references {
            references.add(target, referrer);
        }
        by_document.insert(document, links.targets);
    }
    DocError::unless_any(failures)?;
    Ok((
        assembly,
        SetLinks {
            references,
            by_document,
        },
    ))
}

/// The index of `assembly`'s documents (see [`DocSet::index`]).
fn build_index(assembly: &Assembly) -> Vec<IndexRecord> {
    assembly
        .documents
        .iter()
        .flat_map(|(document, content)| document_records(document, content))
        .collect()
}

/// The records of `document`, whose content is `content`: its own, then its entries' and types'.
fn document_records(document: DocumentId, content: &Document<LinkTarget>) -> Vec<IndexRecord> {
    let blocks = entry_and_type_blocks(&document, &content.body);
    let own = IndexRecord::Document { document };
    let block_records = blocks.into_iter().map(|(record, _)| record);
    std::iter::once(own).chain(block_records).collect()
}

/// Each record's position in `index`, by its target.
fn positions_by_target(index: &[IndexRecord]) -> BTreeMap<Target, usize> {
    let mut positions = BTreeMap::new();
    for (position, record) in index.iter().enumerate() {
        // Documents are distinct, and reading one rejects an entry or type documented twice in it, so no target repeats.
        positions.insert(record.target(), position);
    }
    positions
}

/// `documents` with each link resolved by its document's table in `link_tables`.
fn resolve_documents(
    documents: Documents<LinkTarget>,
    link_tables: &HashMap<DocumentId, LinkTable>,
) -> Documents<ResolvedLink> {
    documents.map(|document, content| {
        let targets = &link_tables[document];
        content.map_links(|link| {
            // With no failures, every Frost link of the document has its target, where a URL has none.
            let found = targets.get(&link).cloned();
            let target = || found.expect("every Frost link of the document has its target");
            match link {
                LinkTarget::Url { url } => ResolvedLink::Url { url },
                LinkTarget::Frost {
                    path,
                    disambiguator,
                } => ResolvedLink::Frost {
                    path,
                    disambiguator,
                    target: target(),
                },
                LinkTarget::Section { path, section } => ResolvedLink::Section {
                    path,
                    section,
                    target: target(),
                },
            }
        })
    })
}

/// The section named `name` in `blocks`, at any depth, if there is one.
fn section_block<'a, L>(blocks: &'a [Block<L>], name: &str) -> Option<&'a Block<L>> {
    blocks.iter().find_map(|block| match block {
        Block::Section {
            name: section_name,
            content,
            ..
        } => {
            if section_name.as_deref() == Some(name) {
                Some(block)
            } else {
                section_block(content, name)
            }
        }
        Block::Entry { body, .. } | Block::Type { body, .. } => section_block(body, name),
        // A list item holds no heading.
        Block::List { .. }
        | Block::Paragraph { .. }
        | Block::Example { .. }
        | Block::Code { .. }
        | Block::Signature { .. }
        | Block::Table { .. } => None,
    })
}

/// Each entry and type in `blocks`, the body of `document`, at any depth, in the order written, with its record.
fn entry_and_type_blocks<'a, L>(
    document: &DocumentId,
    blocks: &'a [Block<L>],
) -> Vec<(IndexRecord, &'a Block<L>)> {
    let mut found = Vec::new();
    for block in blocks {
        let (record, inner) = match block {
            Block::Entry {
                path,
                item_kind,
                body,
                ..
            } => {
                let record = IndexRecord::Entry {
                    document: document.clone(),
                    path: path.clone(),
                    item_kind: *item_kind,
                };
                (Some(record), body.as_slice())
            }
            Block::Type { name, body, .. } => {
                let record = IndexRecord::Type {
                    document: document.clone(),
                    name: name.clone(),
                };
                (Some(record), body.as_slice())
            }
            Block::Section { content, .. } => (None, content.as_slice()),
            Block::List { items, .. } => {
                found.extend(
                    items
                        .iter()
                        .flat_map(|item| entry_and_type_blocks(document, item)),
                );
                continue;
            }
            Block::Paragraph { .. }
            | Block::Example { .. }
            | Block::Code { .. }
            | Block::Signature { .. }
            | Block::Table { .. } => continue,
        };
        found.extend(record.map(|record| (record, block)));
        found.extend(entry_and_type_blocks(document, inner));
    }
    found
}
