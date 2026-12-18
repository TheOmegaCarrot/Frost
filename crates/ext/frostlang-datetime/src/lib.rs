//! Dates, times, and time zones for Frost scripts: calendar components, IANA
//! time zones, and text, built on Frost's Int microseconds.
//!
//! A host installs the extension with [`extension`], and scripts import it as
//! `ext.datetime`:
//!
//! ```
//! use frostlang::ImporterBuilder;
//!
//! let importer = ImporterBuilder::new()
//!     .with_extension(frostlang_datetime::extension())
//!     .expect("no other extension is named `datetime`")
//!     .build();
//! ```
//!
//! The functions it gives scripts are documented for script authors in
//! FrostDoc, which [`docs`] returns and `frost docs` writes as a book.
//!
//! Time zones come from the system's copy of the IANA Time Zone Database. On
//! platforms that never have one, such as Windows, the extension carries its
//! own copy.
//!
//! The `bundled-tzdb` feature builds that copy in on every platform, as a
//! fallback: where the system has a copy, it is still used instead. Enable it
//! for systems that may lack the database, such as minimal containers.

mod calendar;
mod durations;
mod text;
mod value;
mod zone;

use frostlang::Extension;

/// The `ext.datetime` extension.
pub fn extension() -> Extension {
    Extension::builder("datetime")
        .function(calendar::components_frost())
        .function(calendar::instant_frost())
        .function(text::to_string_frost())
        .function(text::to_rfc3339_frost())
        .function(text::to_rfc9557_frost())
        .function(text::format_frost())
        .function(text::parse_frost())
        .function(calendar::weekday_frost())
        .function(calendar::before_frost())
        .function(zone::local_zone_frost())
        .function(durations::parse_duration_frost())
        .function(durations::format_duration_frost())
        .build()
        .with_docs(docs())
}

/// The script-author documentation of `ext.datetime`, which [`extension`] attaches;
/// see [`frostlang::docs`].
pub fn docs() -> Vec<frostlang::MarkdownSource> {
    vec![frostlang::markdown_source!(
        "datetime",
        file = "../docs/datetime.md"
    )]
}
