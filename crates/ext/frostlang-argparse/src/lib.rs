//! Command-line argument parsing for Frost scripts: flags, options,
//! positional arguments, and subcommands, described by a spec, with generated
//! help.
//!
//! A host installs the extension with [`extension`], and scripts import it as
//! `ext.argparse`. The functions it gives scripts are documented for script
//! authors in FrostDoc, which [`docs`] returns and `frost docs` writes as a
//! book.
//!
//! ```
//! use frostlang::ImporterBuilder;
//!
//! let importer = ImporterBuilder::new()
//!     .with_extension(frostlang_argparse::extension())
//!     .expect("no other extension is named `argparse`")
//!     .build();
//! ```

mod command;
mod spec;

use std::path::Path;

use clap::error::ErrorKind;
use frostlang::native::{ArgSite, FromArg};
use frostlang::{
    Extension, FrostError, FrostResult, FrostType, MapKey, NativeCtx, TypeSet, Value, frost_fn,
};

use crate::command::ReadError;
use crate::spec::Spec;

/// The `ext.argparse` extension.
pub fn extension() -> Extension {
    Extension::builder("argparse")
        .function(parse_frost())
        .build()
        .with_docs(docs())
}

/// The script-author documentation of `ext.argparse`, which [`extension`] attaches;
/// see [`frostlang::docs`].
pub fn docs() -> Vec<frostlang::MarkdownSource> {
    vec![frostlang::markdown_source!(
        "argparse",
        file = "../docs/argparse.md"
    )]
}

/// `parse(args, spec)`: how the command line `args` parses as `spec` says.
#[frost_fn]
fn parse(#[frost(ctx)] ctx: &mut NativeCtx<'_>, args: CommandLine, spec: Spec) -> FrostResult {
    let CommandLine(args) = args;
    let program = spec.name.clone().unwrap_or_else(|| program_name(&args[0]));
    let mut command = command::build(&program, &spec.command).bin_name(program);
    // Parsed in place, so that `command` keeps what clap builds as it parses,
    // such as each subcommand's name in usage, for the errors `read` words.
    let outcome = match command.try_get_matches_from_mut(args) {
        Ok(matches) => match command::read(&spec.command, &matches, &command, ctx) {
            Ok(value) => ("value", value),
            Err(ReadError::Invalid(error)) => error_outcome(&error),
            Err(ReadError::Raised(error)) => return Err(error),
        },
        Err(error) => error_outcome(&error),
    };
    Ok(string_keyed_map([outcome]))
}

/// The outcome for `error`, which is not always a failure: clap reports a
/// request for help or the version as an error too.
fn error_outcome(error: &clap::Error) -> (&'static str, Value) {
    let text = trim_trailing_whitespace(&error.render().to_string());
    match error.kind() {
        ErrorKind::DisplayHelp => ("help", text.into()),
        ErrorKind::DisplayVersion => ("version", text.into()),
        // The script decides how to present the error, so the label clap
        // starts it with is dropped.
        _ => (
            "error",
            text.strip_prefix("error: ").unwrap_or(&text).into(),
        ),
    }
}

/// `text` without the trailing whitespace clap leaves where a column is
/// empty, or at the end.
fn trim_trailing_whitespace(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    lines.join("\n").trim_end().to_string()
}

/// The Map of `entries`, each keyed by a String.
pub(crate) fn string_keyed_map<'a>(entries: impl IntoIterator<Item = (&'a str, Value)>) -> Value {
    entries
        .into_iter()
        .map(|(key, value)| (MapKey::from(key), value))
        .collect()
}

/// The name a program run as `invoked_as` goes by: the last component of its
/// path, if it has one.
fn program_name(invoked_as: &str) -> String {
    Path::new(invoked_as).file_name().map_or_else(
        || invoked_as.to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// A command line: the program's name, then its arguments.
struct CommandLine(Vec<String>);

impl FromArg for CommandLine {
    const TYPES: TypeSet = FrostType::ARRAY;

    fn from_arg(value: Value, site: &ArgSite<'_>) -> Result<Self, FrostError> {
        let args = Vec::<String>::from_arg(value, site)?;
        if args.is_empty() {
            return Err(site.requires("non-empty, starting with the program's name"));
        }
        Ok(CommandLine(args))
    }
}
