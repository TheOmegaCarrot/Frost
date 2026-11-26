//! The extension's FrostDoc.

use frostlang_http::{HttpConfig, docs, extension};

use crate::common::runtime;

#[test]
fn the_documentation_passes_its_check() {
    let configuration = extension(HttpConfig::new(runtime()));
    if let Err(error) = frostlang_doc::check_extension(&docs(), [configuration]) {
        panic!("{error}");
    }
}
