//! The extension's FrostDoc.

use frostlang_datetime::{docs, extension};

#[test]
fn the_documentation_passes_its_check() {
    if let Err(error) = frostlang_doc::check_extension(&docs(), [extension()]) {
        panic!("{error}");
    }
}
