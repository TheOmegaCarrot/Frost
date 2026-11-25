//! Why documentation fails its checks, and where.

use std::fmt;

use frostlang::docs::DocsSource;

use crate::IngestError;
use crate::place::{Location, Target};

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
        /// The link's path, as written.
        path: String,
    },
    /// A Frost link resolves to several things.
    AmbiguousLink {
        /// The link's path, as written.
        path: String,
        /// What it may point to.
        targets: Vec<Target>,
    },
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
            Self::FailedExample { ordinal, reasons } => {
                write!(f, "example {ordinal}: {}", reasons.join("; "))
            }
            Self::Unparsable { ordinal, message } => {
                write!(f, "example {ordinal} is not valid Frost: {message}")
            }
            Self::BrokenLink { path } => write!(f, "the link to `{path}` resolves to nothing"),
            Self::AmbiguousLink { path, targets } => {
                let targets: Vec<String> = targets.iter().map(ToString::to_string).collect();
                write!(
                    f,
                    "the link to `{path}` may point to any of {}",
                    targets.join(", ")
                )
            }
        }
    }
}
