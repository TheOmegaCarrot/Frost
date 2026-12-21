//! Why documentation fails its checks, and where.

use std::fmt;

use frostlang::Arity;
use frostlang::docs::MarkdownOrigin;

use crate::ingest::{NAMESPACE_CLASS, SIGNATURE};
use crate::ir::written_section_link;
use crate::place::{DocumentId, Location, PageFamily, Target};
use crate::{Disambiguator, IngestError, ItemKind};

/// Why documentation failed a check: all of its [`Failure`]s.
#[derive(Clone, Debug, PartialEq)]
pub struct DocError(pub(crate) Vec<Failure>);

impl DocError {
    /// Each failure, in the order found.
    pub fn failures(&self) -> &[Failure] {
        &self.0
    }

    /// Success if there are no `failures`, and otherwise the error holding them.
    pub(crate) fn unless_any(failures: Vec<Failure>) -> Result<(), Self> {
        if failures.is_empty() {
            Ok(())
        } else {
            Err(Self(failures))
        }
    }
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self.0.len();
        let plural = if count == 1 { "" } else { "s" };
        write!(f, "the documentation fails {count} check{plural}:")?;
        for failure in &self.0 {
            write!(f, "\n{failure}")?;
        }
        Ok(())
    }
}

impl std::error::Error for DocError {}

/// One way in which documentation fails a check.
#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    /// Where the failing document's Markdown came from.
    pub origin: MarkdownOrigin,
    /// The place in the documentation that fails.
    pub location: Location,
    /// What is wrong there.
    pub problem: Problem,
}

impl Failure {
    /// `problem` at `item`, if any, in `document`, whose Markdown came from `origin`.
    pub(crate) fn at(
        origin: &MarkdownOrigin,
        document: DocumentId,
        item: Option<&str>,
        problem: Problem,
    ) -> Self {
        Self {
            origin: origin.clone(),
            location: Location {
                document,
                item: item.map(str::to_string),
            },
            problem,
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.problem {
            // The error names its own origin and position.
            Problem::Unreadable(error) => write!(f, "{error}"),
            problem => write!(f, "{}: {}: {problem}", self.origin, self.location),
        }
    }
}

/// What is wrong with a place in the documentation.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// The document's Markdown cannot be read.
    Unreadable(IngestError),
    /// A configuration given to the check registers no module at the documented module's path.
    Unregistered {
        /// The configuration's position among those given, from 1.
        configuration: u32,
    },
    /// An item of the module, a Function or an Opaque, has no entry.
    Undocumented {
        /// The item's path within the module.
        item: String,
    },
    /// The entry at the failure's location names nothing in the module.
    NamesNothing,
    /// A namespace document documents a namespace the module has in no configuration.
    UnknownNamespace,
    /// A document beside a module's own is not named for the module and a namespace, as `formats.json` beside `formats`.
    MisnamedDocument {
        /// The name of the module's own document, which the name begins with.
        module: String,
    },
    /// Two of a module's documents document the same namespace.
    DuplicateDocument,
    /// A module's documents do not begin with its own: the first is named for a namespace.
    OwnDocumentNotFirst,
    /// A page's name is not `.`-separated segments, each identifier-like, as `types.numbers`.
    MisnamedPage,
    /// Another page of the same family has the same name.
    DuplicatePage,
    /// A page under another, as `types.numbers` under `types`, does not follow its parent or another page under its parent.
    MisplacedPage {
        /// The name of the page's parent.
        parent: String,
    },
    /// The entry at the failure's location is in the wrong one of its module's documents:
    /// an entry belongs in the document of the innermost namespace holding it that has one, and otherwise in the module's own.
    /// A type's members are exempt: they go wherever the type is.
    MisplacedEntry {
        /// The namespace whose document it belongs in, or `None` for the module's own.
        belongs_in: Option<String>,
    },
    /// The entry or type at the failure's location is documented in another of its module's documents too,
    /// as a type's member is beside an entry of the same path.
    DocumentedTwice,
    /// The entry, or type's member, at the failure's location has the path of a namespace documented in a document of its own,
    /// which alone documents that path.
    EntryForDocumentedNamespace,
    /// A tested example fails its expectation in every configuration.
    FailedExample {
        /// The example's position among the examples under its location, from 1.
        ordinal: u32,
        /// Why it fails, in each configuration, in order.
        reasons: Vec<String>,
    },
    /// An illustrative example is not valid Frost syntax.
    Unparsable {
        /// The example's position among the examples under its location, from 1.
        ordinal: u32,
        /// The parser's message.
        message: String,
    },
    /// The entry at the failure's location documents another kind of item than the module holds at its path.
    KindMismatch {
        /// The kind the entry's Markdown documents.
        documented: ItemKind,
        /// The kind the module's item is.
        actual: ItemKind,
    },
    /// The signature of the entry at the failure's location calls another path than the document's examples call the entry by:
    /// a global by its path, as `split`; an item of a module by the module's name and its path, as `math.round`;
    /// an item in a namespace's document by the namespace's name and its path within it, as `json.encode`;
    /// and a type's member by its own path, as `rng.int`.
    SignaturePathMismatch {
        /// The path the signature calls.
        written: String,
        /// The path the examples call the entry by.
        expected: String,
    },
    /// A line of the signature of the entry at the failure's location does not fit the Function's arity
    /// (see [`check`](crate::check) for the rules).
    SignatureLineMisfit {
        /// The line, as written.
        line: String,
        /// The Function's arity.
        arity: Arity,
    },
    /// The signature of the entry at the failure's location lacks a line the Function's arity calls for
    /// (see [`check`](crate::check) for the rules).
    SignatureLacksLine {
        /// How many names the missing line has before any rest.
        count: usize,
        /// Whether the missing line ends with a rest.
        rest: bool,
        /// The Function's arity.
        arity: Arity,
    },
    /// A Frost link to a path, not a section, resolves to nothing.
    BrokenLink {
        /// The link's path, without its disambiguator.
        path: String,
        /// The link's disambiguator, if it has one.
        disambiguator: Option<Disambiguator>,
    },
    /// A Frost link to a path, not a section, resolves to several things.
    AmbiguousLink {
        /// The link's path, without its disambiguator.
        path: String,
        /// The link's disambiguator, if it has one.
        disambiguator: Option<Disambiguator>,
        /// What it may point to.
        candidates: Vec<Candidate>,
    },
    /// A link to a section names no document by its path: it names an entry, a type, or nothing.
    BrokenSectionLink {
        /// The document's path, as the link writes it.
        path: String,
        /// The section's name.
        section: String,
    },
    /// A link to a section names a document that has no section of that name.
    UnknownSection {
        /// The document's path, as the link writes it.
        path: String,
        /// The section's name.
        section: String,
        /// The document the path names.
        document: DocumentId,
    },
    /// A link to a section names several documents by its path.
    AmbiguousSectionLink {
        /// The documents' path, as the link writes it.
        path: String,
        /// The section's name.
        section: String,
        /// Each document the path names.
        documents: Vec<DocumentId>,
    },
}

/// `count` names, as a failure counts a signature line's.
fn counted_names(count: usize) -> String {
    match count {
        1 => "1 name".to_string(),
        count => format!("{count} names"),
    }
}

/// The arguments a Function of `arity` takes, as a failure describes them, as `2 to 3 arguments`.
fn arguments_taken(arity: Arity) -> String {
    let noun = |count: usize| if count == 1 { "argument" } else { "arguments" };
    match arity {
        Arity::Exact(n) => format!("exactly {n} {}", noun(n)),
        Arity::Between(low, high) => format!("{low} to {high} {}", noun(high)),
        Arity::AtLeast(0) => "any number of arguments".to_string(),
        Arity::AtLeast(n) => format!("at least {n} {}", noun(n)),
    }
}

/// The rule the lines of a signature for a Function of `arity` follow, as a failure states it.
fn arity_rule(arity: Arity) -> String {
    match arity {
        Arity::Exact(n) => format!("every line has {} and no rest", counted_names(n)),
        Arity::Between(low, high) => format!("every line has {low} to {high} names and no rest"),
        Arity::AtLeast(n) => format!(
            "a line without a rest has at least {}, and one with a rest exactly {n} before it",
            counted_names(n)
        ),
    }
}

/// An item of `kind`, with its article, as a failure names it: `a Function`.
fn kind_with_article(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Function => "a Function",
        ItemKind::Constant => "a constant",
        ItemKind::Namespace => "a namespace",
    }
}

/// What the Markdown of an entry documenting an item of `kind` has, which says its kind.
fn kind_marking(kind: ItemKind) -> String {
    match kind {
        ItemKind::Function => format!("a `{SIGNATURE}` fence after its summary"),
        ItemKind::Constant => format!("neither a signature nor `{{.{NAMESPACE_CLASS}}}`"),
        ItemKind::Namespace => format!("`{{.{NAMESPACE_CLASS}}}` on its heading"),
    }
}

/// How an entry documenting an item of `kind` is written: its marking, and for anything but a Function,
/// its place outside any type, whose members are all methods.
fn kind_remedy(kind: ItemKind) -> String {
    match kind {
        ItemKind::Function => kind_marking(kind),
        ItemKind::Constant | ItemKind::Namespace => {
            format!("{}, and sits outside any type", kind_marking(kind))
        }
    }
}

/// One of the things an ambiguous Frost link may point to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// What the link may point to.
    pub target: Target,
    /// Each disambiguator that, prefixing the link's path, points to this alone;
    /// none where no disambiguator tells it apart.
    pub disambiguators: Vec<Disambiguator>,
}

impl Candidate {
    /// This candidate, for a link to `path`, as a failure describes it.
    fn describe(&self, path: &str) -> String {
        let spellings: Vec<String> = self
            .disambiguators
            .iter()
            .map(|&disambiguator| {
                format!("`{}`", Disambiguator::written(Some(disambiguator), path))
            })
            .collect();
        match spellings.as_slice() {
            [] => format!("{} (no disambiguated link reaches it)", self.target),
            _ => format!("{} (as {})", self.target, spellings.join(" or ")),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(error) => write!(f, "{error}"),
            Self::Unregistered { configuration } => write!(
                f,
                "configuration {configuration} registers no module at this path"
            ),
            Self::Undocumented { item } => write!(f, "`{item}` has no entry"),
            Self::NamesNothing => f.write_str("the entry names nothing in the module"),
            Self::UnknownNamespace => f.write_str("the module has no such namespace"),
            Self::MisnamedDocument { module } => write!(
                f,
                "the document is not named for a namespace of `{module}`, as `{module}.<namespace>`"
            ),
            Self::DuplicateDocument => {
                f.write_str("another of the module's documents documents this namespace")
            }
            Self::OwnDocumentNotFirst => f.write_str(
                "a module's own document, named for the module, comes first among its documents",
            ),
            Self::MisnamedPage => f.write_str(
                "a page's name is `.`-separated segments, each identifier-like, as `types.numbers`",
            ),
            Self::DuplicatePage => f.write_str("another page of its family has this name"),
            Self::MisplacedPage { parent } => write!(
                f,
                "a page under `{parent}` comes just after `{parent}` or another page under it"
            ),
            Self::MisplacedEntry {
                belongs_in: Some(namespace),
            } => write!(f, "the entry belongs in the document of `{namespace}`"),
            Self::MisplacedEntry { belongs_in: None } => {
                f.write_str("the entry belongs in the module's own document")
            }
            Self::DocumentedTwice => {
                f.write_str("it is documented in another of the module's documents too")
            }
            Self::EntryForDocumentedNamespace => f.write_str(
                "a namespace of this path has a document of its own, which alone documents it",
            ),
            Self::FailedExample { ordinal, reasons } => {
                write!(f, "example {ordinal}: {}", reasons.join("; "))
            }
            Self::Unparsable { ordinal, message } => {
                write!(f, "example {ordinal} is not valid Frost: {message}")
            }
            Self::KindMismatch { documented, actual } => write!(
                f,
                "the entry documents {}, having {}, but the item is {}, whose entry has {}",
                kind_with_article(*documented),
                kind_marking(*documented),
                kind_with_article(*actual),
                kind_remedy(*actual),
            ),
            Self::SignaturePathMismatch { written, expected } => write!(
                f,
                "the signature calls `{written}`, but the examples call the entry `{expected}`"
            ),
            Self::SignatureLineMisfit { line, arity } => write!(
                f,
                "the signature line `{line}` does not fit the Function, which takes {}: {}",
                arguments_taken(*arity),
                arity_rule(*arity)
            ),
            Self::SignatureLacksLine { count, rest, arity } => write!(
                f,
                "the signature has no line of {}{}, which the Function, taking {}, calls for",
                counted_names(*count),
                if *rest { " then a rest" } else { "" },
                arguments_taken(*arity)
            ),
            Self::BrokenLink {
                path,
                disambiguator,
            } => {
                let written = Disambiguator::written(*disambiguator, path);
                write!(f, "the link to `{written}` resolves to nothing")
            }
            Self::AmbiguousLink {
                path,
                disambiguator,
                candidates,
            } => {
                let written = Disambiguator::written(*disambiguator, path);
                let hint = host_collision_hint(
                    candidates
                        .iter()
                        .map(|candidate| candidate.target.document()),
                );
                let candidates: Vec<String> = candidates
                    .iter()
                    .map(|candidate| candidate.describe(path))
                    .collect();
                write!(
                    f,
                    "the link to `{written}` may point to any of {}{hint}",
                    candidates.join("; ")
                )
            }
            Self::BrokenSectionLink { path, section } => write!(
                f,
                "the link to `{}` resolves to nothing: `{path}` names no document, and only a document has sections",
                written_section_link(path, section)
            ),
            Self::UnknownSection {
                path,
                section,
                document,
            } => write!(
                f,
                "the link to `{}` names no section of {document}",
                written_section_link(path, section)
            ),
            Self::AmbiguousSectionLink {
                path,
                section,
                documents,
            } => {
                let hint = host_collision_hint(documents.iter());
                let documents: Vec<String> = documents.iter().map(ToString::to_string).collect();
                write!(
                    f,
                    "the link to `{}` may name a section of any of {}{hint}",
                    written_section_link(path, section),
                    documents.join("; ")
                )
            }
        }
    }
}

/// The advice ending a failure for a link that may point into any of `documents`:
/// where they include a host's page and a host component named for the host pages' prefix, whose paths the pages share,
/// to rename the component.
fn host_collision_hint<'a>(mut documents: impl Iterator<Item = &'a DocumentId> + Clone) -> String {
    let prefix = PageFamily::Host.prefix();
    let is_host_page = |document: &DocumentId| {
        matches!(
            document,
            DocumentId::Page {
                family: PageFamily::Host,
                ..
            }
        )
    };
    let has_host_page = documents.clone().any(is_host_page);
    let has_namesake_component = documents.any(|document| document.module() == Some(prefix));
    if has_host_page && has_namesake_component {
        format!("; rename the host component `{prefix}`, whose paths the host's pages share")
    } else {
        String::new()
    }
}
