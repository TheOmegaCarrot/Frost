//! HTTP requests for Frost scripts.
//!
//! A host installs the extension with [`extension`], giving it a
//! [`Runtime`] to run requests on, and scripts import it as `ext.http`:
//!
//! ```
//! use frostlang::ImporterBuilder;
//! use frostlang_http::HttpConfig;
//! use frostlang_tokio::Runtime;
//!
//! let importer = ImporterBuilder::new()
//!     .with_extension(frostlang_http::extension(HttpConfig::new(Runtime::new())))
//!     .expect("no other extension is named `http`")
//!     .build();
//! ```
//!
//! The extension is built on [`reqwest`], over TLS from `rustls`, which
//! verifies certificates against the operating system's trust store.
//! Building it needs a C compiler.
//!
//! The functions it gives scripts are documented for script authors in
//! FrostDoc, which [`docs`] returns and `frost docs` writes as a book.

mod auth;
mod client;
mod config;
mod error;
mod exchange;
mod fields;
mod files;
mod urls;

use std::sync::Arc;

use frostlang::Extension;
use frostlang_tokio::Runtime;

/// The host's settings for the `ext.http` extension.
#[derive(Debug, Clone)]
pub struct HttpConfig {
    runtime: Runtime,
    max_body_size: Option<u64>,
}

impl HttpConfig {
    /// Settings running every request on `runtime`, and holding response
    /// bodies of any size.
    pub fn new(runtime: Runtime) -> Self {
        Self {
            runtime,
            max_body_size: None,
        }
    }

    /// Fail a request once its response body exceeds `bytes` bytes, after any
    /// decompression.
    pub fn with_max_body_size(mut self, bytes: u64) -> Self {
        self.max_body_size = Some(bytes);
        self
    }
}

/// The `ext.http` extension, running under `config`.
pub fn extension(config: HttpConfig) -> Extension {
    let config = Arc::new(config);
    Extension::builder("http")
        .value("client", client::client_function(config))
        .function(urls::parse_url_frost())
        .function(urls::build_url_frost())
        .function(fields::form_frost())
        .module("auth", |auth| {
            auth.function(auth::bearer_frost())
                .function(auth::basic_frost())
        })
        .build()
        .with_docs(docs())
}

/// The script-author documentation of `ext.http`, which [`extension`] attaches;
/// see [`frostlang::docs`].
pub fn docs() -> Vec<frostlang::MarkdownSource> {
    vec![frostlang::markdown_source!(
        "http",
        file = "../docs/http.md"
    )]
}
