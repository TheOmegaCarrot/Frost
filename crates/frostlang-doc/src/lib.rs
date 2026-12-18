//! FrostDoc: documentation for Frost's script authors, read from the Markdown that modules carry.
//!
//! A module's documentation arrives as one or more [`MarkdownSource`](frostlang::MarkdownSource)s (see [`frostlang::docs`]).
//! [`Document::read_module`] reads each into a [`Document`], and [`Document::read_page`] reads a page into one:
//! a page about the language, or one of a host's own, about the program that runs scripts.
//! Reading is total: every construct in the Markdown is kept, or reading fails with an [`IngestError`] locating it.
//!
//! The types serialize, through [`frostlang::to_value`], to the Frost form of the documentation:
//! Maps tagged by `kind`, which a Frost script can match on.
//! Every field is present, with Null for an absent value, such as an illustrative example's `expect`.
//! The exception is an [`Expectation`], whose Frost form holds only the keys that apply:
//! there Null is a value (`{result: null}` expects a Null result), so it cannot also mean absent.
//!
//! ```
//! use frostlang::MarkdownSource;
//! use frostlang_doc::{Block, Document};
//!
//! // Lines of Markdown, as a module's documentation file would hold them.
//! // An array of lines, since a doctest drops a leading `# ` from its lines, which a heading has.
//! let markdown = [
//!     "# Geometry",
//!     "",
//!     "Shapes and their measures.",
//!     "",
//!     "## `full_turn`",
//!     "",
//!     "The degrees in a full turn.",
//!     "",
//!     "```frost",
//!     "360 / 4",
//!     "#= {result: 90}",
//!     "```",
//! ]
//! .join("\n");
//! let docs = MarkdownSource::new("geometry", "an example", markdown);
//! let document = Document::read_module(&docs)?;
//! assert!(matches!(&document.body[..], [Block::Entry { path, .. }] if path == "full_turn"));
//! # Ok::<(), frostlang_doc::IngestError>(())
//! ```
//!
//! # The Markdown
//!
//! A document is CommonMark with GFM tables.
//! It begins with its title, a `#` heading, and a summary paragraph.
//!
//! - A heading that is only a code span documents an item of the module: an entry, named by its path, as in `` ## `seed` `` or `` ## `ulid.new` ``.
//!   A summary paragraph follows it. An entry holds no other entry, and each path is documented once.
//! - A heading that is only a code span, marked `{.type}`, documents a type, as in `` ## `rng` {.type} ``:
//!   a kind of value, such as the Rust value an Opaque wraps, or a closure bundle.
//!   A type never documents an item of the module, even one of its name; only an entry does.
//!   A summary paragraph follows it, and its members, if values of the type have any, are entries under it,
//!   each path beginning with the type's name and a `.`. An Opaque has none.
//!   Each type is documented once.
//! - Any other heading begins a section. A heading is at most one level deeper than the one before it, as `###` under `##`.
//!   A heading has no attributes but `{.type}`; a literal `{` or `}` at its end is escaped, as `\{`.
//!   A section's name, which links name it by, is made from its heading's text, a code span giving its code:
//!   the ASCII letters and digits, lowercased, with each run of other characters between them one `-`,
//!   as `rest-parameters` for `Rest parameters`, or `binding-with-as` for ``Binding with `as` ``.
//!   No two sections of a document, wherever they are in it, have the same name.
//!   A heading with no ASCII letter or digit gives its section no name, so no link names it.
//! - A `frost` fence is an example, tested by running it.
//!   It ends with its expectation: lines beginning `#=`, which together are a Frost Map.
//!   The Map holds `result`, the value expected, or `raises`, a fragment of the expected error's message or an Array of them, none blank.
//!   It may also hold `printed`, an Array of the text of each `print`.
//!   A `frost illustrative` fence is an example that is not run, for code with effects or results that can't be pinned;
//!   it is still checked to be valid Frost syntax.
//!   A fence naming another language, or none, is code that is not run.
//!   Every fence is closed.
//! - A `frost signature` fence is an entry's signature: the forms its function is called in, one per line, as in
//!   `reduce(collection, function)` above `reduce(collection, initial, function)`.
//!   It is the first block after an entry's summary, and nothing else has one.
//!   A line is the function's path, as the document's examples call it, then in parentheses a name for each argument, separated by `, `.
//!   The last name may be a rest, `...name`, standing for any number of further arguments, as in `dig(collection, ...keys)`.
//!   Every line calls the same path, names each argument once, and differs from the others; there are no blank lines.
//! - A link is written inline: to a URL, `[text](url)`, or, by the `frost:` scheme, to something documented, `[text](frost:path)`.
//!   The shortcut ``[`path`]`` is a Frost link too. [`DocSet::resolve`] gives what a path may name.
//!   A path may begin with a [`Disambiguator`], as ``[`type@u64`]``, where it alone could name several things;
//!   a shortcut shows the path without it.
//!   A link to a section names its document's path, then `#` and the section's name, as `[text](frost:lang.functions#rest-parameters)`:
//!   always inline, never as a shortcut, and without a disambiguator. [`DocSet::resolve_section_link`] gives what it names.
//! - Paragraphs, bullet and numbered lists, tables, code spans, emphasis, and strong emphasis are as CommonMark has them.
//!   A table row has no more cells than its header; a `|` in a cell is escaped, as `\|`.
//!
//! A page documents no entries or types.
//! Raw HTML, images, block quotes, horizontal rules, indented code, hard line breaks, footnotes, link titles, and link reference definitions are errors.
//!
//! # Checking
//!
//! A module's own crate checks its documentation against the module, in a test,
//! with [`check`], or [`check_extension`] for an extension: entries against items, signatures against arities, examples against their expectations, and links.
//! [`check_core`] checks the core's own documentation, and [`check_host`] a host's: its own pages and its host components'.
//!
//! A [`DocSet`] holds the documentation of a whole build, checked together, and exists only once its checks pass.
//! A host adds its own pages to one with [`DocSet::from_importer_with_host_pages`].
//!
//! # Rendering
//!
//! A backend renders a [`DocSet`] as it is, its links already resolved:
//! it reads the set's documents through [`DocSet::documents`], each a [`Document`] whose links are [`ResolvedLink`]s.
//! [`mdbook::render`] renders one as the source of a book for an unmodified mdbook,
//! and [`frost_module::render`] as the source of a Frost module holding its Frost form.

mod assembly;
mod check;
mod docset;
mod documents;
mod emit;
mod error;
mod expect;
mod failure;
pub mod frost_module;
mod ingest;
mod ir;
mod items;
pub mod mdbook;
mod place;
mod resolve;
mod run;
mod signature;
mod walk;

pub use check::{check, check_core, check_extension, check_host};
pub use docset::{DocSet, IndexRecord, References};
pub use documents::DocumentedModule;
pub use error::IngestError;
pub use failure::{Candidate, DocError, Failure, Problem};
pub use ir::{
    Alignment, Block, CallForm, Disambiguator, Document, Expectation, Inline, LinkTarget, Outcome,
    ResolvedLink,
};
pub use items::ItemKind;
pub use place::{DocumentId, Location, PageFamily, Target};
pub use resolve::Resolution;
