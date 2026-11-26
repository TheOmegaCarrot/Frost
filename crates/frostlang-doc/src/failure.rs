//! Why documentation fails its checks, and where.

use std::fmt;

use frostlang::docs::DocsSource;

use crate::place::{DocumentId, Location, Target};
use crate::{Disambiguator, IngestError};

/// Why documentation failed a check: all of its [`Failure`]s.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckError(pub(crate) Vec<Failure>);

impl CheckError {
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

impl fmt::Display for CheckError {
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

impl std::error::Error for CheckError {}

/// One way in which documentation fails a check.
#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    /// Where the failing document's Markdown came from.
    pub origin: DocsSource,
    /// The place in the documentation that fails.
    pub location: Location,
    /// What is wrong there.
    pub problem: Problem,
}

impl Failure {
    /// `problem` at `item`, if any, in `document`, whose Markdown came from `origin`.
    pub(crate) fn at(
        origin: &DocsSource,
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
    /// A Frost link resolves to nothing.
    BrokenLink {
        /// The link's path, without its disambiguator.
        path: String,
        /// The link's disambiguator, if it has one.
        disambiguator: Option<Disambiguator>,
    },
    /// A Frost link resolves to several things.
    AmbiguousLink {
        /// The link's path, without its disambiguator.
        path: String,
        /// The link's disambiguator, if it has one.
        disambiguator: Option<Disambiguator>,
        /// What it may point to.
        candidates: Vec<Candidate>,
    },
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
                let candidates: Vec<String> = candidates
                    .iter()
                    .map(|candidate| candidate.describe(path))
                    .collect();
                write!(
                    f,
                    "the link to `{written}` may point to any of {}",
                    candidates.join("; ")
                )
            }
        }
    }
}
