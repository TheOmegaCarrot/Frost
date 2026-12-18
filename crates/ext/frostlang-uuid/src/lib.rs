//! UUIDs and ULIDs for Frost scripts.
//!
//! The functions it gives scripts are documented for script authors in FrostDoc,
//! which [`docs`] returns and `frost docs` writes as a book.
//!
//! A host installs the extension with [`extension`], and scripts import it as
//! `ext.uuid`:
//!
//! ```
//! use frostlang::ImporterBuilder;
//!
//! let importer = ImporterBuilder::new()
//!     .with_extension(frostlang_uuid::extension())
//!     .expect("no other extension is named `uuid`")
//!     .build();
//! ```

mod ulids;
mod uuids;

use frostlang::native::Flat;
use frostlang::{Extension, Value};

/// The `ext.uuid` extension.
///
/// The `ext.uuid` extension.
///
/// It takes no configuration; generation draws on the operating system's
/// randomness and the system clock.
pub fn extension() -> Extension {
    Extension::builder("uuid")
        .function(uuids::v4_frost())
        .function(uuids::v7_frost())
        .function(uuids::to_bytes_frost())
        .function(uuids::to_string_frost())
        .function(uuids::version_frost())
        .function(uuids::timestamp_frost())
        .module("ulid", |ulid| {
            ulid.function(ulids::new_frost())
                .function(ulids::to_bytes_frost())
                .function(ulids::to_string_frost())
                .function(ulids::timestamp_frost())
        })
        .build()
        .with_docs(docs())
}

/// The script-author documentation of `ext.uuid`, which [`extension`] attaches;
/// see [`frostlang::docs`].
pub fn docs() -> Vec<frostlang::MarkdownSource> {
    vec![frostlang::markdown_source!(
        "uuid",
        file = "../docs/uuid.md"
    )]
}

/// The ID that `id` holds: text read with `parse`, or exactly 16 Bytes read with
/// `from_bytes`.
fn id_arg<T>(
    id: &Flat,
    parse: impl FnOnce(&str) -> Option<T>,
    from_bytes: impl FnOnce([u8; 16]) -> T,
) -> Option<T> {
    match id {
        Flat::String(text) => parse(text.as_str()),
        Flat::Bytes(bytes) => <[u8; 16]>::try_from(&bytes[..]).ok().map(from_bytes),
    }
}

/// A Unix time in milliseconds of at most 48 bits, which every ID's timestamp
/// is, as Int microseconds.
fn timestamp_value(millis: u64) -> Value {
    let millis = i64::try_from(millis).expect("48 bits fit an Int");
    Value::Int(millis * 1000)
}
