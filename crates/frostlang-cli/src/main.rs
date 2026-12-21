//! `frost`: the reference Frost command-line interface.

use std::env;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use frostlang::{
    DocSetInput, Extension, Importer, ImporterBuilder, MarkdownSource, ModuleMarkdown, Stdlib,
    VmRuntimeConfiguration, markdown_source, stdlib::StdlibConfig,
};
use frostlang_driver::{Driver, Exit};
use frostlang_formats::Formats;
use frostlang_fs_resolver::{DiagnosticStyle, FsResolver};
use frostlang_http::HttpConfig;
use frostlang_tokio::Runtime;

#[cfg(test)]
mod docs_tests;

/// How deeply imports may nest: far deeper than a sound module tree needs, and
/// shallow enough that runaway nesting fails before the native stack runs out.
const MAX_IMPORT_DEPTH: NonZeroU64 = NonZeroU64::new(64).unwrap();

/// How deeply calls may nest: far deeper than any sound recursion needs, and
/// shallow enough that runaway recursion fails before it exhausts memory.
const MAX_CALL_DEPTH: NonZeroU64 = NonZeroU64::new(1_000_000).unwrap();

/// The largest HTTP response body held in memory: generous, while a runaway
/// download still fails before it exhausts memory.
const MAX_HTTP_BODY_SIZE: u64 = 1 << 30;

fn main() -> Exit {
    Driver::new()
        .with_name("frost")
        .with_version(env!("CARGO_PKG_VERSION"))
        .with_configuration(
            VmRuntimeConfiguration::default()
                .with_max_import_depth(Some(MAX_IMPORT_DEPTH))
                .with_max_call_depth(Some(MAX_CALL_DEPTH)),
        )
        .with_importer_for(importer)
        .with_docs(doc_set_input)
        .run_from_env()
}

/// One extension `frost` installs: its documentation, and how to make it.
struct InstalledExtension {
    docs: fn() -> ModuleMarkdown,
    extension: fn() -> Extension,
}

/// Every extension `frost` installs. The importer and the documentation are both made from this list,
/// so an extension cannot be installed without being documented, or documented without being installed.
const EXTENSIONS: [InstalledExtension; 6] = [
    InstalledExtension {
        docs: frostlang_uuid::docs,
        extension: frostlang_uuid::extension,
    },
    InstalledExtension {
        docs: frostlang_sqlite::docs,
        extension: frostlang_sqlite::extension,
    },
    InstalledExtension {
        docs: frostlang_formats::docs,
        extension: || frostlang_formats::extension(Formats::all()),
    },
    InstalledExtension {
        docs: frostlang_datetime::docs,
        extension: frostlang_datetime::extension,
    },
    InstalledExtension {
        docs: frostlang_http::docs,
        extension: || {
            let config = HttpConfig::new(Runtime::new()).with_max_body_size(MAX_HTTP_BODY_SIZE);
            frostlang_http::extension(config)
        },
    },
    InstalledExtension {
        docs: frostlang_argparse::docs,
        extension: frostlang_argparse::extension,
    },
];

/// The standard library `frost` installs and documents.
fn stdlib() -> Stdlib {
    Stdlib::complete(StdlibConfig::default())
}

/// The script-author documentation of `frost` itself, the book's part about the program.
fn host_pages() -> [MarkdownSource; 2] {
    [
        markdown_source!("frost", file = "../docs/frost.md"),
        markdown_source!("frost.data", file = "../docs/frost.data.md"),
    ]
}

/// What `frost docs` documents: the language, the standard library, every extension `frost` installs, and `frost` itself.
fn doc_set_input() -> DocSetInput {
    let input = DocSetInput::new()
        .with_stdlib(&stdlib())
        .with_host_pages(host_pages());
    EXTENSIONS.iter().fold(input, |input, installed| {
        input.with_extension((installed.docs)())
    })
}

/// Everything a script may import: the complete standard library, every
/// first-party extension, and Frost files under the directory of `script`, if
/// there is one, the working directory, and each directory in
/// `FROST_MODULE_PATH`, searched in that order.
fn importer(script: Option<&Path>) -> Arc<Importer> {
    let script_dir = script.map(|script| match script.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.to_path_buf(),
        _ => PathBuf::from("."),
    });
    let module_path: Vec<PathBuf> = env::var_os("FROST_MODULE_PATH")
        .map(|paths| env::split_paths(&paths).collect())
        .unwrap_or_default();
    // As with `PATH`, a directory that does not exist is skipped.
    let roots: Vec<PathBuf> = script_dir
        .into_iter()
        .chain([PathBuf::from(".")])
        .chain(module_path)
        .filter(|root| root.is_dir())
        .collect();
    let importer = EXTENSIONS.iter().fold(
        ImporterBuilder::new().with_stdlib(stdlib()),
        |importer, installed| {
            importer
                .with_extension((installed.extension)())
                .expect("each extension has its own name")
        },
    );
    match FsResolver::new(roots) {
        Ok(resolver) => importer.append_resolver(Arc::new(
            resolver
                .with_symlinks_followed(true)
                // TODO: `--ascii` and `--color` do not reach imported modules'
                // diagnostics, since this importer is built before the command
                // line is parsed.
                .with_diagnostics(DiagnosticStyle::Unicode),
        )),
        // Only a root removed since it was checked fails here; the standard
        // library is still importable.
        Err(_) => importer,
    }
    .build()
}
