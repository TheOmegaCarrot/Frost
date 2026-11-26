//! The extension's FrostDoc.

use frostlang_formats::{Format, Formats, docs, extension};

#[test]
fn the_documentation_passes_its_check() {
    // One configuration per format, as a host providing only that format has: together they cover every module.
    let formats = [
        Format::Cbor,
        Format::Json,
        Format::Msgpack,
        Format::Toml,
        Format::Yaml,
    ];
    let configurations = formats.map(|format| extension(Formats::none().with(format)));
    if let Err(error) = frostlang_doc::check_extension(&docs(), configurations) {
        panic!("{error}");
    }
}
