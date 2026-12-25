//! FrostDoc: documentation for Frost's script authors, read from Markdown.
//!
//! Documentation arrives as a [`DocSetInput`](frostlang::DocSetInput) (see [`frostlang::docs`]),
//! from which [`DocSet::build`] builds a set.
//! Each [`MarkdownSource`](frostlang::MarkdownSource) becomes one [`Document`] of the set: a module's document, or a page.
//! A page is about the language, or, if it is one of a host's own, about the program that runs scripts.
//! Reading is total: every construct in the Markdown is kept, or building fails with a [`Problem::Invalid`] locating it.
//!
//! The types serialize, through [`frostlang::to_value`], to the Frost form of the documentation:
//! Maps tagged by `kind`, which a Frost script can match on.
//! Every field is present, with Null for an absent value, such as an illustrative example's `expect`.
//! The exception is an [`Expectation`], whose Frost form holds only the keys that apply:
//! there Null is a value (`{result: null}` expects a Null result), so it cannot also mean absent.
//!
//! ```
//! use frostlang::{DocSetInput, MarkdownSource, ModuleMarkdown};
//! use frostlang_doc::{Block, DocSet, DocumentId};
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
//! let docs = ModuleMarkdown::new(MarkdownSource::new("geometry", "an example", markdown));
//! let set = DocSet::build(&DocSetInput::new().with_extension(docs))?;
//!
//! let geometry = DocumentId::Module { path: "ext.geometry".to_string() };
//! let document = set.document(&geometry).expect("the set holds the extension's document");
//! assert!(matches!(&document.body[..], [Block::Entry { path, .. }] if path == "full_turn"));
//! # Ok::<(), frostlang_doc::DocError>(())
//! ```
//!
//! # The Markdown
//!
//! A document is CommonMark with GFM tables.
//! It begins with its title, a `#` heading, and a summary paragraph.
//!
//! - A heading that is only a code span documents an item of the module, or a type's member: an entry, named by its path,
//!   as in `` ## `seed` `` or `` ## `ulid.new` ``.
//!   A summary paragraph follows it. An entry holds no other entry, and each path is documented once.
//!   Its Markdown says the kind of item it documents (an [`ItemKind`]):
//!   a Function, if a signature follows its summary (see below);
//!   a namespace, a Map whose keys are items in turn, if its heading is marked `{.namespace}`, as in `` ## `nums` {.namespace} ``;
//!   otherwise a constant, a value that is neither called nor a namespace, an Opaque included.
//!   An entry has a signature or the mark, never both.
//! - A heading that is only a code span, marked `{.type}`, documents a type, as in `` ## `rng` {.type} ``: a kind of value.
//!   A type is a closure bundle, a Map of functions over shared state, or an Opaque; the two are documented alike.
//!   A bundle's members are its methods, each an entry under the type with a signature, its path beginning with the type's name and a `.`.
//!   An Opaque has no members: the functions that work on one are ordinary entries of the module.
//!   A value a bundle holds that is not a Function has no entry under the type:
//!   it is described in the type's prose, or, where the module holds the bundle, by an entry of its own outside the type.
//!   A type never documents an item of the module, even one of its name; only an entry does.
//!   A summary paragraph follows a type's heading, and each type is documented once.
//! - Any other heading begins a section. A heading is at most one level deeper than the one before it, as `###` under `##`.
//!   A heading has no attributes but `{.type}` or `{.namespace}`; a literal `{` or `}` at its end is escaped, as `\{`.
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
//!   The shortcut ``[`path`]`` is a Frost link too.
//!   A path may begin with a [`Disambiguator`], as ``[`type@u64`]``, where it alone could name several things;
//!   a shortcut shows the path without it.
//!   A link to a section names its document's path, then `#` and the section's name, as `[text](frost:lang.functions#rest-parameters)`:
//!   always inline, never as a shortcut, and without a disambiguator.
//!   What a path names is below, in [What a Frost link names](#what-a-frost-link-names).
//!   An extension's documentation links into another extension only where it requires that extension;
//!   an extension merely useful alongside is named in a code span, as `` `ext.formats` ``
//!   (see [`DocSet::build`] and [Checking](#checking)).
//! - Paragraphs, bullet and numbered lists, tables, code spans, emphasis, and strong emphasis are as CommonMark has them.
//!   A table row has no more cells than its header; a `|` in a cell is escaped, as `\|`.
//!
//! A page documents no entries or types.
//! Raw HTML, images, block quotes, horizontal rules, indented code, hard line breaks, footnotes, link titles, and link reference definitions are errors.
//!
//! # What a Frost link names
//!
//! A Frost link's path names something documented in the same set, found by the first of these steps that finds anything:
//!
//! 1. For a link in one of a module's documents, something any of them documents:
//!    an entry or a type, as `seed` or `rng.int`, or a namespace with a document of its own, as `json`.
//!    For a link in the globals' document, a global. A link in a page skips this step.
//! 2. A global, as `map`; a module, as `std.random`, or something documented within it, as `std.random.seed`;
//!    a page, by its family's [prefix](PageFamily::prefix) and its name, as `intro.welcome`, `lang.overview`, or `host.running`;
//!    or the globals' document, `lang.globals`.
//!
//! A link whose path names nothing is broken, and one whose path names several things at the step deciding it is ambiguous,
//! as where a module documents an entry and a type of one name. Neither builds (see [`DocSet::build`], which has one exception).
//!
//! A [`Disambiguator`] keeps, at each step, only what it admits, so the first step finding any of that decides:
//! `type@` keeps types, and `item@` everything else.
//! `global@` looks among the globals alone, as `global@map` in a module with an entry `map` of its own.
//!
//! The path of a link to a section names a document: each step keeps only documents, as only a document has sections.
//! So it finds a namespace's document even where a type shares the namespace's name.
//! The link is broken unless that document has a section of the name after the `#`.
//!
//! # Checking
//!
//! Building a [`DocSet`] never looks at a live module and runs no example. A check does both, in a test:
//! [`check_extension`] checks an extension's documentation, in the extension's crate,
//! or [`check_extension_with_importers`] for an extension that requires another;
//! [`check_host`] checks what a host wrote: its own pages, its host components' documentation, and that what it documents is installed;
//! and [`check_core`] checks the core's own documentation.
//! Each builds a set from a [`DocSetInput`](frostlang::DocSetInput) first, failing as [`DocSet::build`] fails,
//! then checks the documents it is responsible for against live modules, read through [`Importer::modules`](frostlang::Importer::modules).
//!
//! A module's documentation is checked against the module in each importer the check runs against:
//!
//! - Each namespace document documents a namespace the module has with some importer.
//! - Every Function and Opaque of the module, with any importer, has an entry.
//!   A namespace Map or a constant may have one.
//! - Every entry names something in the module, with some importer.
//!   A type's members are checked against the module only when the type is named like one of its namespace Maps,
//!   as a closure bundle the module holds; any other type's members only by the checks below.
//! - Every entry naming something in the module documents that item's [`ItemKind`], with the first importer holding it.
//!   A signature calls the path the document's examples call the entry by (see [`Problem::SignaturePathMismatch`]),
//!   and its lines fit the Function's arity, with the first importer holding it:
//!   for exactly `n` arguments, every line has `n` names and no rest;
//!   for `a` to `b`, every line has `a` to `b` names and no rest, one of them `a` and one `b`;
//!   for at least `n`, a line has `n` names then a rest, a line with a rest has exactly `n` names before it, and one without, at least `n`.
//!   The signature of a type's member naming nothing in the module, such as a member of a closure bundle a function returns,
//!   is checked only for its path.
//! - Every tested example matches its expectation with some importer,
//!   run in a fresh VM importing from that importer, with the module bound to the name of its own document,
//!   or, in a namespace's document, the namespace bound to its own name (`json`, in the document of `formats.json`).
//!   It runs under a budget of calls, so that one that never ends fails.
//!   The VM is fresh, but the importer's modules are not:
//!   a module holding state, such as `std.random`'s shared generator, carries it from one example to the next, in document order.
//! - Every illustrative example is valid Frost syntax.
//! - Every Frost link has a target.
//!   A set may hold a link without one, whose path nothing has fully checked (see [`Link`]);
//!   here such a link fails ([`Problem::BrokenLink`], or [`Problem::BrokenSectionLink`] for a section).
//! - Every Frost link into a module points into one registered by every importer that registers the documented module
//!   ([`Problem::LinkToUnregisteredModule`]). The globals and the pages are in no module, so this never fails a link to them.
//!
//! The globals are checked as a module is, against the functions every script may call.
//! A page's examples and links are checked as a module's are, against the check's one importer, its examples with nothing bound.
//!
//! # Rendering
//!
//! A backend renders a [`DocSet`] as it is: it reads the set's documents through [`DocSet::documents`],
//! each Frost link holding its target already (see [`Link`]).
//! [`mdbook::render`] renders one as the source of a book for an unmodified mdbook,
//! and [`frost_module::render`] as the source of a Frost module holding its Frost form.

mod check;
mod docset;
mod documents;
mod emit;
mod expect;
mod failure;
pub mod frost_module;
mod ingest;
mod ir;
mod live_items;
pub mod mdbook;
mod place;
mod read_documents;
mod resolve;
mod run;
mod signature;
mod walk;

pub use check::{check_core, check_extension, check_extension_with_importers, check_host};
pub use docset::{DocSet, IndexRecord, References};
pub use failure::{Candidate, DocError, Failure, Problem};
pub use ir::{
    Alignment, Block, CallForm, Disambiguator, Document, Expectation, Inline, ItemKind, Link,
    Outcome,
};
pub use place::{DocumentId, Location, PageFamily, Target};
