//! Walking a document's content, noting where each entry, example, and link sits.

use crate::ir::written_section_link;
use crate::place::{DocumentId, Target};
use crate::{Block, CallForm, Disambiguator, Expectation, Inline, ItemKind, LinkTarget};

/// What a document's content holds, each part with the item it sits under.
#[derive(Default)]
pub(crate) struct Contents<'a> {
    pub(crate) entries: Vec<FoundEntry<'a>>,
    pub(crate) types: Vec<&'a str>,
    // The name of each section that has one.
    pub(crate) sections: Vec<&'a str>,
    pub(crate) examples: Vec<FoundExample<'a>>,
    pub(crate) links: Vec<FoundLink<'a>>,
}

pub(crate) struct FoundEntry<'a> {
    pub(crate) path: &'a str,
    pub(crate) item_kind: ItemKind,
    // The type the entry is a member of, if any.
    pub(crate) member_of: Option<&'a str>,
    // Its signature, which reading places first in its body, if it has one.
    pub(crate) signature: Option<FoundSignature<'a>>,
}

pub(crate) struct FoundSignature<'a> {
    // The path its lines call.
    pub(crate) path: &'a str,
    pub(crate) forms: &'a [CallForm],
}

pub(crate) struct FoundExample<'a> {
    // The entry or type the example sits under, if any.
    pub(crate) item: Option<&'a str>,
    // Its position among the examples under the same item (or under none), from 1.
    pub(crate) ordinal: u32,
    pub(crate) code: &'a str,
    // `None` for an illustrative example.
    pub(crate) expect: Option<&'a Expectation>,
}

pub(crate) struct FoundLink<'a> {
    // The innermost entry or type the link sits under, if any.
    pub(crate) item: Option<FoundItem<'a>>,
    pub(crate) target: FrostLink<'a>,
}

/// A Frost link's target, as written: a [`LinkTarget`] other than a URL.
#[derive(Clone, Copy)]
pub(crate) enum FrostLink<'a> {
    /// A link to a path: a [`LinkTarget::Frost`].
    Path {
        path: &'a str,
        disambiguator: Option<Disambiguator>,
    },
    /// A [`LinkTarget::Section`].
    Section { path: &'a str, section: &'a str },
}

impl FrostLink<'_> {
    /// The link's target as written, as `type@u64` or `lang.functions#rest-parameters`.
    pub(crate) fn written(self) -> String {
        match self {
            Self::Path {
                path,
                disambiguator,
            } => Disambiguator::written(disambiguator, path),
            Self::Section { path, section } => written_section_link(path, section),
        }
    }

    /// The [`LinkTarget`] this is.
    pub(crate) fn to_link_target(self) -> LinkTarget {
        match self {
            Self::Path {
                path,
                disambiguator,
            } => LinkTarget::Frost {
                path: path.to_string(),
                disambiguator,
            },
            Self::Section { path, section } => LinkTarget::Section {
                path: path.to_string(),
                section: section.to_string(),
            },
        }
    }
}

impl FoundLink<'_> {
    /// What holds the link in `document`, the document holding it: the innermost entry or type, or else the document itself.
    pub(crate) fn referrer(&self, document: &DocumentId) -> Target {
        let document = document.clone();
        match self.item {
            None => Target::Document { document },
            Some(FoundItem::Entry(path)) => Target::Entry {
                document,
                path: path.to_string(),
            },
            Some(FoundItem::Type(name)) => Target::Type {
                document,
                name: name.to_string(),
            },
        }
    }
}

/// An entry, by its path, or a type, by its name, that parts of a document sit under.
#[derive(Clone, Copy)]
pub(crate) enum FoundItem<'a> {
    Entry(&'a str),
    Type(&'a str),
}

impl<'a> FoundItem<'a> {
    /// The entry's path or the type's name.
    pub(crate) fn name(self) -> &'a str {
        match self {
            Self::Entry(name) | Self::Type(name) => name,
        }
    }
}

impl<'a> Contents<'a> {
    /// The contents of a document with this summary and body.
    pub(crate) fn of(summary: &'a [Inline], body: &'a [Block]) -> Self {
        let mut walker = Walker::default();
        let top = Scope::default();
        walker.inlines(summary, top);
        walker.blocks(body, top);
        walker.contents
    }
}

#[derive(Clone, Copy, Default)]
struct Scope<'a> {
    // The innermost entry or type.
    item: Option<FoundItem<'a>>,
    // The enclosing type.
    type_name: Option<&'a str>,
}

#[derive(Default)]
struct Walker<'a> {
    contents: Contents<'a>,
    // The examples seen so far under each item, and under none.
    examples_seen: std::collections::HashMap<Option<&'a str>, u32>,
}

impl<'a> Walker<'a> {
    fn blocks(&mut self, blocks: &'a [Block], scope: Scope<'a>) {
        for block in blocks {
            self.block(block, scope);
        }
    }

    fn block(&mut self, block: &'a Block, scope: Scope<'a>) {
        match block {
            Block::Paragraph { text } => self.inlines(text, scope),
            Block::Example { code, expect } => {
                let item = scope.item.map(FoundItem::name);
                let seen = self.examples_seen.entry(item).or_default();
                *seen += 1;
                self.contents.examples.push(FoundExample {
                    item,
                    ordinal: *seen,
                    code,
                    expect: expect.as_ref(),
                });
            }
            // An entry notes its own signature.
            Block::Code { .. } | Block::Signature { .. } => {}
            Block::Section {
                title,
                name,
                content,
            } => {
                self.contents.sections.extend(name.as_deref());
                self.inlines(title, scope);
                self.blocks(content, scope);
            }
            Block::Entry {
                path,
                item_kind,
                summary,
                body,
            } => {
                let signature = match body.first() {
                    Some(Block::Signature { path, forms }) => Some(FoundSignature { path, forms }),
                    _ => None,
                };
                self.contents.entries.push(FoundEntry {
                    path,
                    item_kind: *item_kind,
                    member_of: scope.type_name,
                    signature,
                });
                let inner = Scope {
                    item: Some(FoundItem::Entry(path)),
                    ..scope
                };
                self.inlines(summary, inner);
                self.blocks(body, inner);
            }
            Block::Type {
                name,
                summary,
                body,
            } => {
                self.contents.types.push(name);
                let inner = Scope {
                    item: Some(FoundItem::Type(name)),
                    type_name: Some(name),
                };
                self.inlines(summary, inner);
                self.blocks(body, inner);
            }
            Block::List { items, .. } => {
                for item in items {
                    self.blocks(item, scope);
                }
            }
            Block::Table { header, rows, .. } => {
                for cell in header.iter().chain(rows.iter().flatten()) {
                    self.inlines(cell, scope);
                }
            }
        }
    }

    fn inlines(&mut self, inlines: &'a [Inline], scope: Scope<'a>) {
        for inline in inlines {
            match inline {
                Inline::Text { .. } | Inline::Code { .. } => {}
                Inline::Emphasis { text } | Inline::Strong { text } => self.inlines(text, scope),
                Inline::Link { target, text } => {
                    let frost_link = match target {
                        LinkTarget::Frost {
                            path,
                            disambiguator,
                        } => Some(FrostLink::Path {
                            path,
                            disambiguator: *disambiguator,
                        }),
                        LinkTarget::Section { path, section } => {
                            Some(FrostLink::Section { path, section })
                        }
                        LinkTarget::Url { .. } => None,
                    };
                    self.contents
                        .links
                        .extend(frost_link.map(|target| FoundLink {
                            item: scope.item,
                            target,
                        }));
                    self.inlines(text, scope);
                }
            }
        }
    }
}
