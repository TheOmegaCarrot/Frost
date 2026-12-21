//! Documentation for script authors, as Markdown, and what a documentation set is built from.
//!
//! One Markdown document is a [`MarkdownSource`].
//! A module's documentation is a [`ModuleMarkdown`].
//! An extension crate defines its documentation with [`markdown_source!`](crate::markdown_source),
//! in a function beside the one making its [`Extension`](crate::Extension):
//!
//! ```
//! use frostlang::docs::ModuleMarkdown;
//! use frostlang::{Extension, Value, markdown_source};
//!
//! /// The script-author documentation of `ext.geometry`.
//! pub fn docs() -> ModuleMarkdown {
//!     ModuleMarkdown::new(markdown_source!(
//!         "geometry",
//!         r"# Geometry
//!
//! Shapes and their measures.
//! "
//!     ))
//!     .with_namespace(markdown_source!(
//!         "geometry.units",
//!         r"# Units
//!
//! Measures of angles.
//! "
//!     ))
//! }
//!
//! /// The `ext.geometry` extension.
//! pub fn extension() -> Extension {
//!     Extension::builder("geometry")
//!         .module("units", |units| units.value("full_turn", Value::Int(360)))
//!         .build()
//! }
//! ```
//!
//! Keeping `docs` apart from `extension` lets tooling read the documentation without building the extension, which may need configuration.
//! The two meet where a host or a test puts them together.
//!
//! A [`DocSetInput`] holds everything a program documents: the core's own documents, the standard library a host provides,
//! its extensions and host components, and its own pages. The `frostlang-doc` crate builds a documentation set from one.
//!
//! # Documentation in a build
//!
//! The `docs` feature decides whether [`markdown_source!`](crate::markdown_source) compiles Markdown into a build at all.
//! It is off by default, and is best left for the final binary to decide:
//! a library enabling it would force documentation on every build using it.

use std::borrow::Cow;

use crate::Stdlib;

/// One document for script authors: the documentation of a module, of one of its namespaces (see [`ModuleMarkdown`]),
/// or one page, about the language or about a host; Markdown, named for what it documents.
///
/// Make one with [`markdown_source!`](crate::markdown_source), or, for documentation made at runtime, with [`new`](Self::new).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownSource {
    name: Cow<'static, str>,
    origin: MarkdownOrigin,
    markdown: Option<Cow<'static, str>>,
}

/// Where the Markdown of a [`MarkdownSource`] came from, for tools reporting problems in it.
/// [`Display`](std::fmt::Display) gives a short description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownOrigin {
    /// A file, read by [`markdown_source!`](crate::markdown_source).
    File {
        /// The package invoking the macro.
        package: &'static str,
        /// The file's path as written, relative to the directory of `included_by`.
        path: &'static str,
        /// The source file invoking the macro, as [`file!`] names it.
        included_by: &'static str,
    },
    /// Markdown written inline in a [`markdown_source!`](crate::markdown_source) invocation.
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
    /// The label given to [`MarkdownSource::new`].
    Label(Cow<'static, str>),
}

impl std::fmt::Display for MarkdownOrigin {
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

impl MarkdownSource {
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
            origin: MarkdownOrigin::Label(label.into()),
            markdown: Some(markdown.into()),
        }
    }

    // `markdown` is `None` where the build leaves it out.
    pub(crate) const fn from_macro(
        name: &'static str,
        origin: MarkdownOrigin,
        markdown: Option<&'static str>,
    ) -> Self {
        Self {
            name: Cow::Borrowed(name),
            origin,
            markdown: match markdown {
                Some(markdown) => Some(Cow::Borrowed(markdown)),
                None => None,
            },
        }
    }

    /// The name of what is documented: a module's own name, as `uuid` for the extension imported as `ext.uuid`;
    /// the module's and a namespace's, as `formats.json`; or a page's.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where the Markdown came from, for tools reporting problems in it.
    pub fn origin(&self) -> &MarkdownOrigin {
        &self.origin
    }

    /// The Markdown, or `None` where this build leaves it out (see [`markdown_source!`](crate::markdown_source)).
    pub fn markdown(&self) -> Option<&str> {
        self.markdown.as_deref()
    }
}

/// Makes the [`MarkdownSource`] named by its first argument from Markdown in a file, or written inline:
///
/// ```
/// use frostlang::{MarkdownSource, markdown_source};
///
/// const INLINE: MarkdownSource = markdown_source!(
///     "geometry",
///     r"# Geometry
///
/// Shapes and their measures.
/// "
/// );
/// ```
///
/// A file is named as [`include_str!`] names one, relative to the file invoking the macro:
/// `markdown_source!("geometry", file = "geometry.md")`.
///
/// Without the `docs` feature of this crate, the Markdown is left out of the build:
/// the file is never read, and the [`MarkdownSource`] holds no Markdown.
/// The feature is this crate's, not the invoking crate's.
/// A path is therefore checked only by a build with the feature,
/// so a crate defining its docs should test with it enabled.
///
/// The result can initialize a `const` or `static`.
#[macro_export]
macro_rules! markdown_source {
    ($name:expr, file = $path:literal $(,)?) => {
        $crate::__private::macro_markdown_source(
            $name,
            $crate::__private::MarkdownOrigin::File {
                package: ::core::env!("CARGO_PKG_NAME"),
                path: $path,
                included_by: ::core::file!(),
            },
            $crate::__markdown_source_text!(file = $path),
        )
    };
    ($name:expr, $markdown:literal $(,)?) => {
        $crate::__private::macro_markdown_source(
            $name,
            $crate::__private::MarkdownOrigin::Inline {
                package: ::core::env!("CARGO_PKG_NAME"),
                file: ::core::file!(),
                line: ::core::line!(),
                column: ::core::column!(),
            },
            $crate::__markdown_source_text!($markdown),
        )
    };
}

// The Markdown `markdown_source!` keeps, decided by this crate's `docs` feature.
// It is defined once per state of the feature, rather than testing the feature in its expansion,
// because a `cfg` in an expansion is evaluated in the invoking crate, against that crate's features.
#[cfg(feature = "docs")]
#[doc(hidden)]
#[macro_export]
macro_rules! __markdown_source_text {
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
macro_rules! __markdown_source_text {
    (file = $path:literal) => {
        ::core::option::Option::None
    };
    // The unused `const` keeps inline Markdown type-checked without the feature, while emitting nothing.
    ($markdown:literal) => {{
        const _: &str = $markdown;
        ::core::option::Option::None
    }};
}

/// The documentation of one module: its own document, and one for each namespace of the module documented in a document of its own.
///
/// The module's own document is named for the module, as `formats` for the extension imported as `ext.formats`;
/// a namespace's document is named for the module and the namespace, as `formats.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleMarkdown {
    own: MarkdownSource,
    namespaces: Vec<MarkdownSource>,
}

impl ModuleMarkdown {
    /// The documentation of the module that `own`, its own document, is named for.
    pub fn new(own: MarkdownSource) -> Self {
        Self {
            own,
            namespaces: Vec::new(),
        }
    }

    /// Adds the document of one of the module's namespaces.
    #[must_use]
    pub fn with_namespace(mut self, namespace: MarkdownSource) -> Self {
        self.namespaces.push(namespace);
        self
    }

    /// The module's name: its own document's.
    pub fn name(&self) -> &str {
        self.own.name()
    }

    /// The module's own document.
    pub fn own(&self) -> &MarkdownSource {
        &self.own
    }

    /// The documents of the module's namespaces, in the order added.
    pub fn namespaces(&self) -> &[MarkdownSource] {
        &self.namespaces
    }
}

/// What a documentation set is built from (by the `frostlang-doc` crate):
/// the Markdown of everything a program documents, each module at the path a script imports it by.
/// It always holds the core's own documents: the globals, the introduction, and the language reference.
///
/// Every builder method adds, and none replaces. Adding validates nothing:
/// building the set reports whatever is wrong with what was added, such as a module or a page given twice.
#[derive(Clone, Debug, Default)]
pub struct DocSetInput {
    modules: Vec<(String, ModuleMarkdown)>,
    host_pages: Vec<MarkdownSource>,
}

impl DocSetInput {
    /// The core's own documents alone: no modules, and no host pages.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the documentation of each module `stdlib` holds, each at `std.<name>`, as a script imports it.
    #[must_use]
    pub fn with_stdlib(mut self, stdlib: &Stdlib) -> Self {
        self.modules.extend(
            stdlib
                .modules()
                .iter()
                .map(|module| (format!("std.{}", module.name()), module.docs().clone())),
        );
        self
    }

    /// Adds an extension's documentation, at `ext.<name>`, `<name>` being its [`name`](ModuleMarkdown::name).
    ///
    /// The documentation names that path, so an extension a host installs under another name
    /// ([`Extension::rename`](crate::Extension::rename)) is not documented by adding it.
    #[must_use]
    pub fn with_extension(mut self, docs: ModuleMarkdown) -> Self {
        self.modules.push((format!("ext.{}", docs.name()), docs));
        self
    }

    /// Adds a host component's documentation, at its [`name`](ModuleMarkdown::name).
    /// The name must not be `std`, `ext`, `intro`, `lang`, or `host`, roots the documentation claims:
    /// building a set from an input holding such a component fails.
    #[must_use]
    pub fn with_component(mut self, docs: ModuleMarkdown) -> Self {
        self.modules.push((docs.name().to_string(), docs));
        self
    }

    /// Adds `pages`, the host's own pages, about the program that runs scripts, in reading order, after any already added.
    /// Each is linked to as `host.<name>`, its [`name`](MarkdownSource::name).
    #[must_use]
    pub fn with_host_pages(mut self, pages: impl IntoIterator<Item = MarkdownSource>) -> Self {
        self.host_pages.extend(pages);
        self
    }

    /// The globals' document: the functions every script may call without importing anything.
    pub fn globals(&self) -> &MarkdownSource {
        &GLOBALS
    }

    /// The pages introducing the language to a newcomer, in reading order.
    pub fn introduction(&self) -> &[MarkdownSource] {
        &INTRODUCTION
    }

    /// The pages of the language's reference, in reading order.
    pub fn language(&self) -> &[MarkdownSource] {
        &LANGUAGE
    }

    /// The host's own pages, in reading order.
    pub fn host_pages(&self) -> &[MarkdownSource] {
        &self.host_pages
    }

    /// Each module added, with the path a script imports it by, in the order added.
    pub fn modules(&self) -> impl Iterator<Item = (&str, &ModuleMarkdown)> {
        self.modules
            .iter()
            .map(|(path, docs)| (path.as_str(), docs))
    }
}

// The core's own documents.
// A page's name is its path among its family's pages: `basics`, or `types.numbers` for a page under `types`.
// A page under another comes after it, and before any page outside it.

static GLOBALS: MarkdownSource = crate::markdown_source!("globals", file = "vm/globals.md");

static INTRODUCTION: [MarkdownSource; 9] = [
    crate::markdown_source!("welcome", file = "docs/introduction/welcome.md"),
    crate::markdown_source!("basics", file = "docs/introduction/basics.md"),
    crate::markdown_source!("decisions", file = "docs/introduction/decisions.md"),
    crate::markdown_source!("collections", file = "docs/introduction/collections.md"),
    crate::markdown_source!("functions", file = "docs/introduction/functions.md"),
    crate::markdown_source!("iteration", file = "docs/introduction/iteration.md"),
    crate::markdown_source!("matching", file = "docs/introduction/matching.md"),
    crate::markdown_source!("errors", file = "docs/introduction/errors.md"),
    crate::markdown_source!("modules", file = "docs/introduction/modules.md"),
];

static LANGUAGE: [MarkdownSource; 13] = [
    crate::markdown_source!("overview", file = "docs/language/overview.md"),
    crate::markdown_source!("lexical", file = "docs/language/lexical.md"),
    crate::markdown_source!("types", file = "docs/language/types.md"),
    crate::markdown_source!("types.numbers", file = "docs/language/types/numbers.md"),
    crate::markdown_source!("types.text", file = "docs/language/types/text.md"),
    crate::markdown_source!(
        "types.collections",
        file = "docs/language/types/collections.md"
    ),
    crate::markdown_source!("expressions", file = "docs/language/expressions.md"),
    crate::markdown_source!("operators", file = "docs/language/operators.md"),
    crate::markdown_source!("errors", file = "docs/language/errors.md"),
    crate::markdown_source!("bindings", file = "docs/language/bindings.md"),
    crate::markdown_source!("functions", file = "docs/language/functions.md"),
    crate::markdown_source!("patterns", file = "docs/language/patterns.md"),
    crate::markdown_source!("modules", file = "docs/language/modules.md"),
];
