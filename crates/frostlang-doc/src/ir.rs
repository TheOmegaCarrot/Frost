//! The typed form of script-author documentation.

use frostlang::{Nullable, Value};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::place::Target;

// Serializes an absent value as Null, so that the Frost form of the documentation always has every field,
// and a script may read any of them with plain `.` access.
pub(crate) fn as_nullable<T: Serialize, S: Serializer>(
    value: &Option<T>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    Nullable(value.as_ref()).serialize(serializer)
}

/// One document: a module's own (the globals', a `std.*` module's, an extension's, or a host component's),
/// one of a module's namespaces' (see [`frostlang::docs`]), or a page (see [`DocumentId::Page`](crate::DocumentId::Page)).
///
/// Read a module's document from its Markdown with [`Document::read_module`], and a page with [`Document::read_page`];
/// write either back with [`Document::to_markdown`].
///
/// `L` is what its links point to: as read, a [`LinkTarget`];
/// in a [`DocSet`](crate::DocSet), whose links are checked, a [`ResolvedLink`].
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Document<L = LinkTarget> {
    /// The document's name, as its [`MarkdownSource`](frostlang::MarkdownSource) gives it.
    /// A module's own document is named for the module, as `geometry`, and a namespace's for the module and the namespace, as `geometry.units`;
    /// a page is named by its path among the pages of its family, as `functions.closures` (see [`DocumentId::Page`](crate::DocumentId::Page)).
    pub name: String,
    /// The title, from the document's single top-level heading.
    pub title: String,
    /// What the document is about, in brief: the paragraph after the title.
    pub summary: Vec<Inline<L>>,
    /// Everything after the summary, in the order written.
    /// A page holds no [`Block::Entry`] or [`Block::Type`].
    pub body: Vec<Block<L>>,
}

impl<L> Document<L> {
    /// This document with each link's target replaced by what `f` gives for it, called on each link in the order written:
    /// the summary's, then the body's.
    pub fn map_links<M>(self, mut f: impl FnMut(L) -> M) -> Document<M> {
        let Self {
            name,
            title,
            summary,
            body,
        } = self;
        Document {
            name,
            title,
            summary: map_inlines(summary, &mut f),
            body: map_blocks(body, &mut f),
        }
    }
}

impl<L> Block<L> {
    /// This block with each link's target replaced by what `f` gives for it, called on each link in the order written.
    pub fn map_links<M>(self, mut f: impl FnMut(L) -> M) -> Block<M> {
        self.map_with(&mut f)
    }

    // Takes `f` by reference, as the recursion needs: a generic `impl FnMut` passed down as `&mut f` would nest without end.
    fn map_with<M, F: FnMut(L) -> M>(self, f: &mut F) -> Block<M> {
        match self {
            Self::Paragraph { text } => Block::Paragraph {
                text: map_inlines(text, f),
            },
            Self::Example { code, expect } => Block::Example { code, expect },
            Self::Code { language, code } => Block::Code { language, code },
            Self::Signature { path, forms } => Block::Signature { path, forms },
            Self::Section {
                title,
                name,
                content,
            } => Block::Section {
                title: map_inlines(title, f),
                name,
                content: map_blocks(content, f),
            },
            Self::Entry {
                path,
                item_kind,
                summary,
                body,
            } => Block::Entry {
                path,
                item_kind,
                summary: map_inlines(summary, f),
                body: map_blocks(body, f),
            },
            Self::Type {
                name,
                summary,
                body,
            } => Block::Type {
                name,
                summary: map_inlines(summary, f),
                body: map_blocks(body, f),
            },
            Self::List { ordered, items } => Block::List {
                ordered,
                items: items.into_iter().map(|item| map_blocks(item, f)).collect(),
            },
            Self::Table {
                alignments,
                header,
                rows,
            } => Block::Table {
                alignments,
                header: header
                    .into_iter()
                    .map(|cell| map_inlines(cell, f))
                    .collect(),
                rows: rows
                    .into_iter()
                    .map(|row| row.into_iter().map(|cell| map_inlines(cell, f)).collect())
                    .collect(),
            },
        }
    }
}

impl<L> Inline<L> {
    /// This element with each link's target replaced by what `f` gives for it, called on each link in the order written:
    /// a link's own before any within its text.
    pub fn map_links<M>(self, mut f: impl FnMut(L) -> M) -> Inline<M> {
        self.map_with(&mut f)
    }

    fn map_with<M, F: FnMut(L) -> M>(self, f: &mut F) -> Inline<M> {
        match self {
            Self::Text { text } => Inline::Text { text },
            Self::Code { code } => Inline::Code { code },
            Self::Emphasis { text } => Inline::Emphasis {
                text: map_inlines(text, f),
            },
            Self::Strong { text } => Inline::Strong {
                text: map_inlines(text, f),
            },
            Self::Link { target, text } => {
                let target = f(target);
                Inline::Link {
                    target,
                    text: map_inlines(text, f),
                }
            }
        }
    }
}

/// The name of a section titled `title` (see [`Block::Section`]), if it is not empty.
pub(crate) fn section_name<L>(title: &[Inline<L>]) -> Option<String> {
    let mut text = String::new();
    push_plain_text(title, &mut text);
    name_from_text(&text)
}

/// Appends the plain text of `inlines` to `text`: each element's text, a code span's code, and a link's text.
fn push_plain_text<L>(inlines: &[Inline<L>], text: &mut String) {
    for inline in inlines {
        match inline {
            Inline::Text { text: plain } => text.push_str(plain),
            Inline::Code { code } => text.push_str(code),
            Inline::Emphasis { text: inner }
            | Inline::Strong { text: inner }
            | Inline::Link { text: inner, .. } => push_plain_text(inner, text),
        }
    }
}

/// The name of a section whose title's plain text is `text`, if it is not empty:
/// its ASCII letters and digits, lowercased, each run of other characters between them one `-`.
pub(crate) fn name_from_text(text: &str) -> Option<String> {
    let name = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("-");
    (!name.is_empty()).then_some(name)
}

/// A Frost link's destination after the scheme, as written, split into what comes before any `#` and the section's name after it.
pub(crate) fn split_section(written: &str) -> (&str, Option<&str>) {
    match written.split_once('#') {
        Some((path, section)) => (path, Some(section)),
        None => (written, None),
    }
}

/// A link to the section named `section` of the document at `path`, as its destination after the scheme writes it.
pub(crate) fn written_section_link(path: &str, section: &str) -> String {
    format!("{path}#{section}")
}

fn map_blocks<L, M, F: FnMut(L) -> M>(blocks: Vec<Block<L>>, f: &mut F) -> Vec<Block<M>> {
    blocks.into_iter().map(|block| block.map_with(f)).collect()
}

fn map_inlines<L, M, F: FnMut(L) -> M>(inlines: Vec<Inline<L>>, f: &mut F) -> Vec<Inline<M>> {
    inlines
        .into_iter()
        .map(|inline| inline.map_with(f))
        .collect()
}

/// One block of content, whose links point to `L`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Block<L = LinkTarget> {
    /// A paragraph of prose.
    Paragraph {
        /// The paragraph's text.
        text: Vec<Inline<L>>,
    },
    /// Frost code, tested unless illustrative.
    Example {
        /// The code, without its expectation.
        code: String,
        /// What running the code is expected to do, or `None` for an illustrative example, which is not run.
        #[serde(serialize_with = "as_nullable")]
        expect: Option<Expectation>,
    },
    /// Code in another language, or none, which is never run.
    Code {
        /// The language its fence names, if any.
        #[serde(serialize_with = "as_nullable")]
        language: Option<String>,
        /// The code.
        code: String,
    },
    /// The forms a function is called in: the signature of the entry whose body it begins.
    Signature {
        /// The function's path, as the document's examples call it, as `split`, `math.round`, or `rng.int`.
        path: String,
        /// Each form, in the order written.
        forms: Vec<CallForm>,
    },
    /// A titled section, holding the content under its heading.
    Section {
        /// The heading's text.
        title: Vec<Inline<L>>,
        /// The name a [`LinkTarget::Section`] names the section by, made from its title as the crate documentation's
        /// [Markdown](crate#the-markdown) states, as `rest-parameters` for the title `Rest parameters`;
        /// `None` where the title makes no name.
        #[serde(serialize_with = "as_nullable")]
        name: Option<String>,
        /// The content under the heading.
        content: Vec<Block<L>>,
    },
    /// The documentation of one item of a module, or of a type's member.
    Entry {
        /// The entry's path: an item's path within the module, as `seed` or `ulid.new`,
        /// or a member's, beginning with its type's name, as `rng.int`.
        path: String,
        /// The kind of item documented, as the entry's Markdown says.
        item_kind: ItemKind,
        /// What the item is or does, in brief: the paragraph after its heading.
        summary: Vec<Inline<L>>,
        /// Everything else documenting the item.
        body: Vec<Block<L>>,
    },
    /// A kind of value a module's functions return, such as a bundle of functions over shared state, with its members.
    Type {
        /// The name of the type, which its members' paths begin with.
        name: String,
        /// What the type is and where it comes from, in brief: the paragraph after its heading.
        summary: Vec<Inline<L>>,
        /// Everything else documenting the type, including an [`Entry`](Block::Entry) for each member.
        body: Vec<Block<L>>,
    },
    /// A list, each of whose items is content of its own.
    List {
        /// Whether the items are numbered.
        ordered: bool,
        /// The items.
        items: Vec<Vec<Block<L>>>,
    },
    /// A table.
    Table {
        /// How each column is aligned.
        alignments: Vec<Alignment>,
        /// The header row's cells.
        header: Vec<Vec<Inline<L>>>,
        /// The body rows, each a list of cells.
        rows: Vec<Vec<Vec<Inline<L>>>>,
    },
}

/// The kind of item an [entry](Block::Entry) documents, which its Markdown says
/// (see the crate documentation's [Markdown](crate#the-markdown)).
///
/// Its Frost form is its name in snake case, as `'function'`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// A Function: the entry has a signature.
    Function,
    /// A value that is neither called nor a namespace, such as an Int or an Opaque.
    Constant,
    /// A Map whose keys are items in turn: the entry's heading is marked `{.namespace}`.
    Namespace,
}

/// One form a function is called in, as one line of a [`Block::Signature`] writes it:
/// a name for each argument, and perhaps a rest, as `dig(collection, ...keys)`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CallForm {
    /// The name of each fixed argument, in order.
    pub parameters: Vec<String>,
    /// The name of the rest, standing for any number of further arguments, if the form has one.
    #[serde(serialize_with = "as_nullable")]
    pub rest: Option<String>,
}

impl CallForm {
    /// This form as a signature line writes it, called by `path`, as `dig(collection, ...keys)`.
    pub fn written(&self, path: &str) -> String {
        let rest = self.rest.iter().map(|rest| format!("...{rest}"));
        let names: Vec<String> = self.parameters.iter().cloned().chain(rest).collect();
        format!("{path}({})", names.join(", "))
    }
}

/// What running a tested example is expected to do, as its `#=` lines say.
///
/// Its Frost form is a Map shaped as those lines write one:
/// `result`, or `raises` (always an Array of fragments, even where one String was written),
/// and `printed` only where expected.
#[derive(Clone, Debug, PartialEq)]
pub struct Expectation {
    /// How the run ends.
    pub outcome: Outcome,
    /// The text of each `print`, in order, where expected; otherwise what is printed is not checked.
    pub printed: Option<Vec<String>>,
}

/// How a tested example's run is expected to end.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// It completes, with this value: plain data, holding no Function or Opaque.
    Result(Value),
    /// It raises an error whose message contains each of these fragments, ignoring case.
    Raises(Vec<String>),
}

impl Serialize for Expectation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Hand-written: no derived shape gives one key named by the outcome.
        let mut map = serializer.serialize_map(None)?;
        match &self.outcome {
            Outcome::Result(value) => map.serialize_entry("result", value)?,
            Outcome::Raises(fragments) => map.serialize_entry("raises", fragments)?,
        }
        if let Some(printed) = &self.printed {
            map.serialize_entry("printed", printed)?;
        }
        map.end()
    }
}

/// How a table column is aligned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Alignment {
    /// As the renderer chooses.
    None,
    /// To the left.
    Left,
    /// Centered.
    Center,
    /// To the right.
    Right,
}

/// An element of text within a block, whose links point to `L`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Inline<L = LinkTarget> {
    /// Plain text.
    Text {
        /// The text.
        text: String,
    },
    /// Code, as in `seed(n)`.
    Code {
        /// The code.
        code: String,
    },
    /// Emphasized text.
    Emphasis {
        /// The emphasized text.
        text: Vec<Inline<L>>,
    },
    /// Strongly emphasized text.
    Strong {
        /// The strongly emphasized text.
        text: Vec<Inline<L>>,
    },
    /// A link.
    Link {
        /// What the link points to.
        target: L,
        /// The link's text.
        text: Vec<Inline<L>>,
    },
}

/// What a link points to.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LinkTarget {
    /// Something documented in Frost's documentation, other than a section (see [`LinkTarget::Section`]), by its path:
    /// `[text](frost:path)`, or the shortcut ``[`path`]``, the path perhaps with a disambiguator, as `type@u64`.
    Frost {
        /// The path, without its disambiguator.
        path: String,
        /// What kind of thing the path names, where the link says.
        #[serde(serialize_with = "as_nullable")]
        disambiguator: Option<Disambiguator>,
    },
    /// A section of a document in Frost's documentation, by the document's path and the section's name:
    /// `[text](frost:path#section)`, as `[text](frost:lang.functions#rest-parameters)`.
    ///
    /// Its Frost form's `kind` is `frost_section`, since a [`Block::Section`]'s `kind` is `section`.
    #[serde(rename = "frost_section")]
    Section {
        /// The document's path.
        path: String,
        /// The section's [name](Block::Section::name).
        section: String,
    },
    /// Anything else, by its URL.
    Url {
        /// The URL.
        url: String,
    },
}

/// What a link of a [`DocSet`](crate::DocSet) points to, its Frost links resolved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ResolvedLink {
    /// Something documented in Frost's documentation, other than a section (see [`ResolvedLink::Section`]),
    /// as a [`LinkTarget::Frost`] names it.
    Frost {
        /// The path, as written, without its disambiguator.
        path: String,
        /// The disambiguator, as written, if any.
        #[serde(serialize_with = "as_nullable")]
        disambiguator: Option<Disambiguator>,
        /// What the path names, or `None` where the set leaves it out
        /// (see [`Resolution::Unavailable`](crate::Resolution::Unavailable)): then a renderer shows the link's text alone.
        #[serde(serialize_with = "as_nullable")]
        target: Option<Target>,
    },
    /// A section of a document in Frost's documentation, as a [`LinkTarget::Section`] names it.
    ///
    /// Its Frost form's `kind` is `frost_section`, as for a [`LinkTarget::Section`].
    #[serde(rename = "frost_section")]
    Section {
        /// The document's path, as written.
        path: String,
        /// The section's name, as written.
        section: String,
        /// The section, a [`Target::Section`], or `None` where the set leaves it out
        /// (see [`Resolution::Unavailable`](crate::Resolution::Unavailable)): then a renderer shows the link's text alone.
        #[serde(serialize_with = "as_nullable")]
        target: Option<Target>,
    },
    /// Anything else, by its URL.
    Url {
        /// The URL.
        url: String,
    },
}

/// What kind of thing a Frost link names, written as a prefix of its path, as in `type@u64`,
/// where the path alone could name more than one thing (see [`DocSet::resolve`](crate::DocSet::resolve)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Disambiguator {
    /// `type@`: a type.
    Type,
    /// `item@`: anything but a type, such as an entry or a namespace's document.
    Item,
    /// `global@`: a global.
    Global,
}

impl Disambiguator {
    pub(crate) const ALL: [Self; 3] = [Self::Type, Self::Item, Self::Global];

    /// The prefix a path carries for this disambiguator, as `type@`.
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Type => "type@",
            Self::Item => "item@",
            Self::Global => "global@",
        }
    }

    // `written` split into its disambiguator, if it has one, and its path.
    // `Err` gives the prefix of a path with a `@` naming no disambiguator.
    pub(crate) fn split(written: &str) -> Result<(Option<Self>, &str), &str> {
        let Some((prefix, path)) = written.split_once('@') else {
            return Ok((None, written));
        };
        Self::ALL
            .into_iter()
            .find(|disambiguator| disambiguator.prefix().strip_suffix('@') == Some(prefix))
            .map(|disambiguator| (Some(disambiguator), path))
            .ok_or(prefix)
    }

    // `path` as written with `disambiguator`, if any.
    pub(crate) fn written(disambiguator: Option<Self>, path: &str) -> String {
        let prefix = disambiguator.map_or("", Self::prefix);
        format!("{prefix}{path}")
    }
}
