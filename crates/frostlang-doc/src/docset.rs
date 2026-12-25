//! A whole set of documentation, well-formed, its links resolved among its documents.

use std::collections::{BTreeMap, BTreeSet};

use frostlang::DocSetInput;
use serde::{Serialize, Serializer};

use crate::documents::Documents;
use crate::failure::DocError;
use crate::ir::as_nullable;
use crate::place::{DocumentId, Target};
use crate::read_documents::{Origins, read_documents};
use crate::resolve::resolve_links;
use crate::{Block, Document, ItemKind};

/// The documentation of a program, well-formed, with every Frost link resolved: ready for a backend.
///
/// [`build`](Self::build) makes one from a [`DocSetInput`]:
/// the globals and the pages about the language, and whatever else the input holds,
/// such as standard library modules, extensions, host components, and a host's own pages.
/// Each Frost link of its [`documents`](Self::documents) holds its [`Target`], if the set has it (see [`Link`](crate::Link));
/// [`index`](Self::index) lists what the set documents, and [`references`](Self::references) what links to each target.
///
/// Its Frost form, through [`frostlang::to_value`], is a Map:
///
/// - `documents`: each document in [reading order](Self::documents), as `{document, content}`:
///   its [`DocumentId`] and its [`Document`].
/// - `index`: each [`IndexRecord`], in the [order of the index](Self::index).
/// - `references`: the Frost form of its [`References`].
#[derive(Clone, Debug)]
pub struct DocSet {
    pub(crate) documents: Documents,
    index: Vec<IndexRecord>,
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

    pub(crate) fn add(&mut self, target: Target, referrer: Target) {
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
    /// - A document cannot be read ([`NotIncluded`](crate::Problem::NotIncluded), [`Invalid`](crate::Problem::Invalid)).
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
    ///   it has no target, and renders as its text (see [`Link`](crate::Link)).
    ///   So a set holding an extension's documentation holds that of every extension it links into.
    ///
    /// The pages of each family, the host's and the core's alike, are named by these rules:
    ///
    /// - A name is one or more segments separated by `.`, each identifier-like, as `running` or `running.arguments`.
    /// - No two pages of a family share a name.
    /// - A page whose name has a `.` is under the page named by what comes before its last `.`, its parent, as `running` for `running.arguments`.
    ///   It comes just after its parent or another page under its parent, so a family's pages read as a tree, each page before those under it.
    pub fn build(input: &DocSetInput) -> Result<Self, DocError> {
        Self::build_with_origins(input).map(|(set, _)| set)
    }

    /// The set [`build`](Self::build) makes, with where each of its documents came from, for a check to locate its failures by.
    pub(crate) fn build_with_origins(input: &DocSetInput) -> Result<(Self, Origins), DocError> {
        let (mut documents, origins) = read_documents(input)?;
        let references = resolve_links(&mut documents, &origins)?;
        let set = Self {
            index: build_index(&documents),
            documents,
            references,
        };
        Ok((set, origins))
    }

    /// Each document of the set with its content, in reading order:
    /// the globals; the introduction's pages, then the reference's, then the host's, each in reading order;
    /// then each module, in path order, its own document followed by its namespaces' in path order.
    pub fn documents(&self) -> impl Iterator<Item = (&DocumentId, &Document)> {
        self.documents.iter()
    }

    /// The content of `document`, if it is one of the set's.
    pub fn document(&self, document: &DocumentId) -> Option<&Document> {
        self.documents.get(document)
    }

    /// Everything the set documents: each document, in reading order, followed by its entries and types in the order written,
    /// a type's members after it.
    pub fn index(&self) -> &[IndexRecord] {
        &self.index
    }

    /// Each target that Frost links in the set point to, with what links to it.
    pub fn references(&self) -> &References {
        &self.references
    }
}

impl Serialize for DocSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct DocumentForm<'a> {
            document: &'a DocumentId,
            content: &'a Document,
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

/// The index of `documents` (see [`DocSet::index`]).
fn build_index(documents: &Documents) -> Vec<IndexRecord> {
    let mut index = Vec::new();
    for (document, content) in documents.iter() {
        index.push(IndexRecord::Document {
            document: document.clone(),
        });
        add_records(&mut index, document, &content.body);
    }
    index
}

/// Adds to `index` the record of each entry and type in `blocks`, blocks of `document`, in the order written.
fn add_records(index: &mut Vec<IndexRecord>, document: &DocumentId, blocks: &[Block]) {
    for block in blocks {
        match block {
            // An entry holds no other, and no type.
            Block::Entry {
                path, item_kind, ..
            } => index.push(IndexRecord::Entry {
                document: document.clone(),
                path: path.clone(),
                item_kind: *item_kind,
            }),
            Block::Type { name, body, .. } => {
                index.push(IndexRecord::Type {
                    document: document.clone(),
                    name: name.clone(),
                });
                add_records(index, document, body);
            }
            Block::Section { content, .. } => add_records(index, document, content),
            // A list item holds no heading, and so neither an entry nor a type.
            Block::List { .. }
            | Block::Paragraph { .. }
            | Block::Example { .. }
            | Block::Code { .. }
            | Block::Signature { .. }
            | Block::Table { .. } => {}
        }
    }
}
