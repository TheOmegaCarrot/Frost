//! Walking a document's content: noting where each entry, example, and link sits, or visiting its links to change them.

use crate::{Block, CallForm, Document, Expectation, Inline, ItemKind, Link};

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
    pub(crate) link: &'a Link,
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
    /// What `document` holds.
    pub(crate) fn of(document: &'a Document) -> Self {
        let mut walker = Walker::default();
        let top = Scope::default();
        walker.inlines(&document.summary, top);
        walker.blocks(&document.body, top);
        walker.contents
    }
}

/// Calls `visit` on each link of `document`, in the order written, with the innermost entry or type the link sits under, if any.
pub(crate) fn visit_links_mut(
    document: &mut Document,
    mut visit: impl FnMut(Option<FoundItem>, &mut Link),
) {
    visit_inline_links(&mut document.summary, None, &mut visit);
    visit_block_links(&mut document.body, None, &mut visit);
}

// These take `visit` by reference, as the recursion needs: an `impl FnMut` passed down as `&mut visit` would nest without end.

fn visit_block_links<F: FnMut(Option<FoundItem>, &mut Link)>(
    blocks: &mut [Block],
    item: Option<FoundItem>,
    visit: &mut F,
) {
    for block in blocks {
        match block {
            Block::Paragraph { text } => visit_inline_links(text, item, visit),
            Block::Example { .. } | Block::Code { .. } | Block::Signature { .. } => {}
            Block::Section { title, content, .. } => {
                visit_inline_links(title, item, visit);
                visit_block_links(content, item, visit);
            }
            Block::Entry {
                path,
                summary,
                body,
                ..
            } => {
                let item = Some(FoundItem::Entry(path));
                visit_inline_links(summary, item, visit);
                visit_block_links(body, item, visit);
            }
            Block::Type {
                name,
                summary,
                body,
            } => {
                let item = Some(FoundItem::Type(name));
                visit_inline_links(summary, item, visit);
                visit_block_links(body, item, visit);
            }
            Block::List { items, .. } => {
                for list_item in items {
                    visit_block_links(list_item, item, visit);
                }
            }
            Block::Table { header, rows, .. } => {
                for cell in header.iter_mut().chain(rows.iter_mut().flatten()) {
                    visit_inline_links(cell, item, visit);
                }
            }
        }
    }
}

fn visit_inline_links<F: FnMut(Option<FoundItem>, &mut Link)>(
    inlines: &mut [Inline],
    item: Option<FoundItem>,
    visit: &mut F,
) {
    for inline in inlines {
        match inline {
            Inline::Text { .. } | Inline::Code { .. } => {}
            Inline::Emphasis { text } | Inline::Strong { text } => {
                visit_inline_links(text, item, visit);
            }
            Inline::Link { target, text } => {
                visit(item, target);
                visit_inline_links(text, item, visit);
            }
        }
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
                    self.contents.links.push(FoundLink {
                        item: scope.item,
                        link: target,
                    });
                    self.inlines(text, scope);
                }
            }
        }
    }
}
