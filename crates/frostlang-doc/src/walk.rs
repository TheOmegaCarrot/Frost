//! Walking a document's content, noting where each entry, example, and link sits.

use crate::{Block, Disambiguator, Expectation, Inline, LinkTarget};

/// What a document's content holds, each part with the item it sits under.
#[derive(Default)]
pub(crate) struct Contents<'a> {
    pub(crate) entries: Vec<FoundEntry<'a>>,
    pub(crate) types: Vec<&'a str>,
    pub(crate) examples: Vec<FoundExample<'a>>,
    pub(crate) links: Vec<FoundLink<'a>>,
}

pub(crate) struct FoundEntry<'a> {
    pub(crate) path: &'a str,
    // The type the entry is a member of, if any.
    pub(crate) member_of: Option<&'a str>,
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
    // The entry or type the link sits under, if any.
    pub(crate) item: Option<&'a str>,
    pub(crate) path: &'a str,
    pub(crate) disambiguator: Option<Disambiguator>,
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

    /// The path of every entry and the name of every type.
    pub(crate) fn documented(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.entries
            .iter()
            .map(|entry| entry.path)
            .chain(self.types.iter().copied())
    }
}

#[derive(Clone, Copy, Default)]
struct Scope<'a> {
    // The innermost entry or type.
    item: Option<&'a str>,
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
                let seen = self.examples_seen.entry(scope.item).or_default();
                *seen += 1;
                self.contents.examples.push(FoundExample {
                    item: scope.item,
                    ordinal: *seen,
                    code,
                    expect: expect.as_ref(),
                });
            }
            Block::Code { .. } => {}
            Block::Section { title, content } => {
                self.inlines(title, scope);
                self.blocks(content, scope);
            }
            Block::Entry {
                path,
                summary,
                body,
            } => {
                self.contents.entries.push(FoundEntry {
                    path,
                    member_of: scope.type_name,
                });
                let inner = Scope {
                    item: Some(path),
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
                    item: Some(name),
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
                    if let LinkTarget::Frost {
                        path,
                        disambiguator,
                    } = target
                    {
                        self.contents.links.push(FoundLink {
                            item: scope.item,
                            path,
                            disambiguator: *disambiguator,
                        });
                    }
                    self.inlines(text, scope);
                }
            }
        }
    }
}
