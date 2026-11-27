//! Documentation for script authors, carried by the modules it documents.
//!
//! A module's documentation is one or more [`Docs`]: the module's own, named for the module,
//! and perhaps one for each namespace of the module documented in a document of its own, named for the module and the namespace, as `geometry.units`.
//! An extension crate defines its documentation with [`frost_docs!`](crate::frost_docs), in a function beside the one making its [`Extension`](crate::Extension),
//! and attaches it with [`Extension::with_docs`](crate::Extension::with_docs):
//!
//! ```
//! use frostlang::{Docs, Extension, Value, frost_docs};
//!
//! /// The script-author documentation of `ext.geometry`.
//! pub fn docs() -> Vec<Docs> {
//!     vec![
//!         frost_docs!(
//!             "geometry",
//!             r"# Geometry
//!
//! Shapes and their measures.
//! "
//!         ),
//!         frost_docs!(
//!             "geometry.units",
//!             r"# Units
//!
//! Measures of angles.
//! "
//!         ),
//!     ]
//! }
//!
//! /// The `ext.geometry` extension.
//! pub fn extension() -> Extension {
//!     Extension::builder("geometry")
//!         .module("units", |units| units.value("full_turn", Value::Int(360)))
//!         .build()
//!         .with_docs(docs())
//! }
//! ```
//!
//! Keeping `docs` apart from `extension` lets tooling read the documentation without building the extension, which may need configuration.
//! Having `extension` attach it keeps a configured [`Importer`](crate::Importer) self-describing (see [`Importer::modules`](crate::Importer::modules)).
//!
//! # Documentation in a build
//!
//! The `docs` feature decides whether [`frost_docs!`](crate::frost_docs) compiles Markdown into a build at all.
//! It is off by default, and is best left for the final binary to decide:
//! a library enabling it would force documentation on every build using it.
//!
//! This crate documents the globals ([`globals`]) and the language itself: an [`introduction`] and a reference ([`language`]).
//! Each standard library module carries its own documentation (see [`StdlibModule::docs`](crate::StdlibModule::docs)).

use std::borrow::Cow;

/// One document for script authors: the documentation of a module, of one of its namespaces (see the [module](self) docs),
/// or of one page about the language; Markdown, named for what it documents.
///
/// Make one with [`frost_docs!`](crate::frost_docs), or, for documentation made at runtime, with [`new`](Self::new).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Docs {
    name: Cow<'static, str>,
    source: DocsSource,
    markdown: Option<Cow<'static, str>>,
}

/// Where the Markdown of a [`Docs`] came from, for tools reporting problems in it.
/// [`Display`](std::fmt::Display) gives a short description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocsSource {
    /// A file, read by [`frost_docs!`](crate::frost_docs).
    File {
        /// The package invoking the macro.
        package: &'static str,
        /// The file's path as written, relative to the directory of `included_by`.
        path: &'static str,
        /// The source file invoking the macro, as [`file!`] names it.
        included_by: &'static str,
    },
    /// Markdown written inline in a [`frost_docs!`](crate::frost_docs) invocation.
    Inline {
        /// The package invoking the macro.
        package: &'static str,
        /// The source file invoking the macro, as [`file!`] names it.
        file: &'static str,
        /// The line of the invocation, from 1.
        line: u32,
        /// The column of the invocation, from 1.
        column: u32,
    },
    /// The label given to [`Docs::new`].
    Label(Cow<'static, str>),
}

impl std::fmt::Display for DocsSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File {
                path, included_by, ..
            } => write!(f, "{path} (included by {included_by})"),
            Self::Inline {
                file, line, column, ..
            } => write!(f, "{file}:{line}:{column}"),
            Self::Label(label) => f.write_str(label),
        }
    }
}

impl Docs {
    /// Documentation named `name`, holding `markdown`.
    /// `label` says where the Markdown came from, for tools reporting problems in it.
    ///
    /// The Markdown is kept whether or not the `docs` feature is enabled.
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<Cow<'static, str>>,
        markdown: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            source: DocsSource::Label(label.into()),
            markdown: Some(markdown.into()),
        }
    }

    // `markdown` is `None` where the build leaves it out.
    pub(crate) const fn from_macro(
        name: &'static str,
        source: DocsSource,
        markdown: Option<&'static str>,
    ) -> Self {
        Self {
            name: Cow::Borrowed(name),
            source,
            markdown: match markdown {
                Some(markdown) => Some(Cow::Borrowed(markdown)),
                None => None,
            },
        }
    }

    /// The name of what is documented: a module's own name, as `uuid` for the extension imported as `ext.uuid`;
    /// the module's and a namespace's, as `formats.json`; or a page's.
    ///
    /// A module's name here is the one it is known by in documentation,
    /// even where a host has registered the module under another.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where the Markdown came from, for tools reporting problems in it.
    pub fn source(&self) -> &DocsSource {
        &self.source
    }

    /// The Markdown, or `None` where this build leaves it out (see [`frost_docs!`](crate::frost_docs)).
    pub fn markdown(&self) -> Option<&str> {
        self.markdown.as_deref()
    }
}

/// Makes the [`Docs`] named by its first argument from Markdown in a file, or written inline:
///
/// ```
/// use frostlang::{Docs, frost_docs};
///
/// const INLINE: Docs = frost_docs!(
///     "geometry",
///     r"# Geometry
///
/// Shapes and their measures.
/// "
/// );
/// ```
///
/// A file is named as [`include_str!`] names one, relative to the file invoking the macro:
/// `frost_docs!("geometry", file = "geometry.md")`.
///
/// Without the `docs` feature of this crate, the Markdown is left out of the build:
/// the file is never read, and the [`Docs`] holds no Markdown.
/// The feature is this crate's, not the invoking crate's.
/// A path is therefore checked only by a build with the feature,
/// so a crate defining its docs should test with it enabled.
///
/// The result can initialize a `const` or `static`.
#[macro_export]
macro_rules! frost_docs {
    ($name:expr, file = $path:literal $(,)?) => {
        $crate::__private::macro_docs(
            $name,
            $crate::__private::DocsSource::File {
                package: ::core::env!("CARGO_PKG_NAME"),
                path: $path,
                included_by: ::core::file!(),
            },
            $crate::__frost_docs_markdown!(file = $path),
        )
    };
    ($name:expr, $markdown:literal $(,)?) => {
        $crate::__private::macro_docs(
            $name,
            $crate::__private::DocsSource::Inline {
                package: ::core::env!("CARGO_PKG_NAME"),
                file: ::core::file!(),
                line: ::core::line!(),
                column: ::core::column!(),
            },
            $crate::__frost_docs_markdown!($markdown),
        )
    };
}

// The Markdown `frost_docs!` keeps, decided by this crate's `docs` feature.
// It is defined once per state of the feature, rather than testing the feature in its expansion,
// because a `cfg` in an expansion is evaluated in the invoking crate, against that crate's features.
#[cfg(feature = "docs")]
#[doc(hidden)]
#[macro_export]
macro_rules! __frost_docs_markdown {
    (file = $path:literal) => {
        ::core::option::Option::Some(::core::include_str!($path))
    };
    ($markdown:literal) => {
        ::core::option::Option::Some($markdown)
    };
}

#[cfg(not(feature = "docs"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __frost_docs_markdown {
    (file = $path:literal) => {
        ::core::option::Option::None
    };
    // The unused `const` keeps inline Markdown type-checked without the feature, while emitting nothing.
    ($markdown:literal) => {{
        const _: &str = $markdown;
        ::core::option::Option::None
    }};
}

/// The documentation of the globals: the functions every script may call without importing anything.
pub fn globals() -> Docs {
    crate::frost_docs!("globals", file = "vm/globals.md")
}

/// The pages introducing the language to a newcomer, in reading order.
///
/// A page's name is its path among these pages: `basics`, or `functions.closures` for a page under `functions`.
/// A page under another comes after it, and before any page outside it.
pub fn introduction() -> &'static [Docs] {
    static PAGES: [Docs; 9] = [
        crate::frost_docs!("welcome", file = "docs/introduction/welcome.md"),
        crate::frost_docs!("basics", file = "docs/introduction/basics.md"),
        crate::frost_docs!("decisions", file = "docs/introduction/decisions.md"),
        crate::frost_docs!("collections", file = "docs/introduction/collections.md"),
        crate::frost_docs!("functions", file = "docs/introduction/functions.md"),
        crate::frost_docs!("iteration", file = "docs/introduction/iteration.md"),
        crate::frost_docs!("matching", file = "docs/introduction/matching.md"),
        crate::frost_docs!("errors", file = "docs/introduction/errors.md"),
        crate::frost_docs!("modules", file = "docs/introduction/modules.md"),
    ];
    &PAGES
}

/// The pages of the language's reference, in reading order, named as the [`introduction`]'s pages are.
pub fn language() -> &'static [Docs] {
    static PAGES: [Docs; 13] = [
        crate::frost_docs!("overview", file = "docs/language/overview.md"),
        crate::frost_docs!("lexical", file = "docs/language/lexical.md"),
        crate::frost_docs!("types", file = "docs/language/types.md"),
        crate::frost_docs!("types.numbers", file = "docs/language/types/numbers.md"),
        crate::frost_docs!("types.text", file = "docs/language/types/text.md"),
        crate::frost_docs!(
            "types.collections",
            file = "docs/language/types/collections.md"
        ),
        crate::frost_docs!("expressions", file = "docs/language/expressions.md"),
        crate::frost_docs!("operators", file = "docs/language/operators.md"),
        crate::frost_docs!("errors", file = "docs/language/errors.md"),
        crate::frost_docs!("bindings", file = "docs/language/bindings.md"),
        crate::frost_docs!("functions", file = "docs/language/functions.md"),
        crate::frost_docs!("patterns", file = "docs/language/patterns.md"),
        crate::frost_docs!("modules", file = "docs/language/modules.md"),
    ];
    &PAGES
}
