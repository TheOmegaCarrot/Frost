//! The typed form of script-author documentation.

use frostlang::{Nullable, Value};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

// Serializes an absent value as Null, so that the Frost form of the documentation always has every field,
// and a script may read any of them with plain `.` access.
fn as_nullable<T: Serialize, S: Serializer>(
    value: &Option<T>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    Nullable(value.as_ref()).serialize(serializer)
}

/// One document of a module's documentation (the globals, a `std.*` module, an extension, or a host component):
/// the module's own document, or that of one of its namespaces (see [`frostlang::docs`]).
///
/// Read one from its Markdown with [`Module::from_docs`], and write it back with [`Module::to_markdown`].
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Module {
    /// The document's name, as its [`Docs`](frostlang::Docs) gives it: the module's own name, as `geometry`,
    /// or the module's and a namespace's, as `geometry.units`.
    pub name: String,
    /// The title, from the document's single top-level heading.
    pub title: String,
    /// What the module is for, in brief: the paragraph after the title.
    pub summary: Vec<Inline>,
    /// Everything after the summary, in the order written.
    pub body: Vec<Block>,
}

/// One page about the language: prose and examples, documenting no module.
///
/// Read one from its Markdown with [`Page::from_docs`], and write it back with [`Page::to_markdown`].
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Page {
    /// The page's name, as its [`Docs`](frostlang::Docs) gives it.
    pub name: String,
    /// The title, from the document's single top-level heading.
    pub title: String,
    /// What the page is about, in brief: the paragraph after the title.
    pub summary: Vec<Inline>,
    /// Everything after the summary, in the order written.
    /// A page holds no [`Block::Entry`] or [`Block::Type`].
    pub body: Vec<Block>,
}

/// One block of content.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Block {
    /// A paragraph of prose.
    Paragraph {
        /// The paragraph's text.
        text: Vec<Inline>,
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
    /// A titled section, holding the content under its heading.
    Section {
        /// The heading's text.
        title: Vec<Inline>,
        /// The content under the heading.
        content: Vec<Block>,
    },
    /// The documentation of one item of a module, such as a function or a constant.
    Entry {
        /// The item's path within the module, as in `seed` or `ulid.new`.
        path: String,
        /// What the item is or does, in brief: the paragraph after its heading.
        summary: Vec<Inline>,
        /// Everything else documenting the item.
        body: Vec<Block>,
    },
    /// A kind of value a module's functions return, such as a bundle of functions over shared state, with its members.
    Type {
        /// The name of the type, which its members' paths begin with.
        name: String,
        /// What the type is and where it comes from, in brief: the paragraph after its heading.
        summary: Vec<Inline>,
        /// Everything else documenting the type, including an [`Entry`](Block::Entry) for each member.
        body: Vec<Block>,
    },
    /// A list, each of whose items is content of its own.
    List {
        /// Whether the items are numbered.
        ordered: bool,
        /// The items.
        items: Vec<Vec<Block>>,
    },
    /// A table.
    Table {
        /// How each column is aligned.
        alignments: Vec<Alignment>,
        /// The header row's cells.
        header: Vec<Vec<Inline>>,
        /// The body rows, each a list of cells.
        rows: Vec<Vec<Vec<Inline>>>,
    },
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

/// An element of text within a block.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Inline {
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
        text: Vec<Inline>,
    },
    /// Strongly emphasized text.
    Strong {
        /// The strongly emphasized text.
        text: Vec<Inline>,
    },
    /// A link.
    Link {
        /// What the link points to.
        target: LinkTarget,
        /// The link's text.
        text: Vec<Inline>,
    },
}

/// What a link points to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LinkTarget {
    /// Something documented in Frost's documentation, by its path:
    /// `[text](frost:path)`, or the shortcut ``[`path`]``, the path perhaps with a disambiguator, as `type@u64`.
    Frost {
        /// The path, without its disambiguator.
        path: String,
        /// What kind of thing the path names, where the link says.
        #[serde(serialize_with = "as_nullable")]
        disambiguator: Option<Disambiguator>,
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
