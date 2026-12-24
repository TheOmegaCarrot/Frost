//! The integration tests, built as one binary: each file here is a module.

// Shared harness.
mod geometry;
mod helpers;

mod canonical_spelling;
mod check_scope;
mod checked_links;
mod checking;
mod disambiguators;
mod doc_set;
mod frost_form;
mod frost_module;
mod host_pages;
mod ingestion;
mod mdbook;
mod module_names;
mod namespaces;
mod rejections;
mod resolved_set;
mod round_trip;
mod sections;
mod signatures;
