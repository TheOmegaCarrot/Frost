//! The integration tests, built as one binary: each file here is a module.

// Shared harness.
mod helpers;

mod canonical_spelling;
mod frost_form;
mod ingestion;
mod rejections;
mod round_trip;
