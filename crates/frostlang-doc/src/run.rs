//! Running a tested example against its expectation, and parsing an illustrative one.

use std::num::NonZeroU64;
use std::sync::{Arc, Mutex};

use frostlang::compile::{CompilerOptions, compile_in_scope};
use frostlang::{Importer, Value, Vm, VmRuntimeConfiguration};

use crate::{Expectation, Outcome};

/// What an example runs against: the modules it may import, and the documented module, bound to its name.
pub(crate) struct Fixture {
    pub(crate) importer: Arc<Importer>,
    pub(crate) binding: Option<(String, Value)>,
}

/// The calls an example may make, so that a mistaken one fails rather than hanging the check.
const FUEL: u64 = 1_000_000;

/// The file name examples are compiled and parsed as.
const FILE_NAME: &str = "example";

/// Runs `code` in a fresh VM from `fixture`, and says how the run differs from `expect`, if it does.
pub(crate) fn run(code: &str, expect: &Expectation, fixture: &Fixture) -> Result<(), String> {
    let (actual, printed) = execute(code, fixture)?;
    compare_outcome(&expect.outcome, &actual)?;
    compare_printed(expect.printed.as_deref(), &printed)
}

/// How running `code` in a fresh VM from `fixture` ends, its value or its error's message,
/// and the text of each `print` it makes; or why it can't run.
fn execute(code: &str, fixture: &Fixture) -> Result<(Result<Value, String>, Vec<String>), String> {
    let scope: Vec<&str> = fixture
        .binding
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    let output = compile_in_scope(FILE_NAME, code, CompilerOptions::new(), &scope)
        .map_err(|diagnostics| format!("it does not compile: {}", diagnostics.render_narrated()))?;
    let closure = output
        .code
        .close(fixture.binding.clone())
        .expect("the only name the example is compiled in scope of is bound");
    let printed = Arc::new(Mutex::new(Vec::new()));
    let sink = {
        let printed = Arc::clone(&printed);
        move |text: &str| printed.lock().unwrap().push(text.to_string())
    };
    let configuration = VmRuntimeConfiguration::default()
        .with_fuel(NonZeroU64::new(FUEL))
        .with_print_sink(Arc::new(sink));
    let actual = Vm::factory()
        .configuration(configuration)
        .with_importer(Arc::clone(&fixture.importer))
        .build(closure)
        .run()
        .map(|result| result.tail().clone())
        .map_err(|error| error.into_error().message().into_owned());
    let printed = printed.lock().unwrap().clone();
    Ok((actual, printed))
}

/// Says how `printed` differs from `expected`, if anything is expected.
fn compare_printed(expected: Option<&[String]>, printed: &[String]) -> Result<(), String> {
    match expected {
        Some(expected) if expected != printed => Err(format!(
            "expected it to print {}, but it printed {}",
            frost_array(expected),
            frost_array(printed)
        )),
        _ => Ok(()),
    }
}

/// Says how `actual`, a run's value or error message, differs from `expected`.
fn compare_outcome(expected: &Outcome, actual: &Result<Value, String>) -> Result<(), String> {
    match (expected, actual) {
        (Outcome::Result(expected), Ok(result)) if result == expected => Ok(()),
        (Outcome::Result(expected), Ok(result)) => Err(format!(
            "expected the result {}, but got {}",
            expected.to_debug_string(),
            result.to_debug_string()
        )),
        (Outcome::Result(expected), Err(message)) => Err(format!(
            "expected the result {}, but it raised: {message}",
            expected.to_debug_string()
        )),
        (Outcome::Raises(fragments), Ok(result)) => Err(format!(
            "expected an error mentioning {}, but it completed with {}",
            frost_array(fragments),
            result.to_debug_string()
        )),
        (Outcome::Raises(fragments), Err(message)) => {
            let lowered = message.to_lowercase();
            let missing: Vec<String> = fragments
                .iter()
                .filter(|fragment| !lowered.contains(&fragment.to_lowercase()))
                .cloned()
                .collect();
            if missing.is_empty() {
                Ok(())
            } else {
                Err(format!(
                    "the error does not mention {}; it reads: {message}",
                    frost_array(&missing)
                ))
            }
        }
    }
}

/// `texts` as a Frost Array of Strings, as an expectation writes them.
fn frost_array(texts: &[String]) -> String {
    let texts: Vec<Value> = texts
        .iter()
        .map(|text| Value::from(text.as_str()))
        .collect();
    Value::from(texts).to_debug_string()
}

/// Parses `code`, an illustrative example, failing with the parser's message.
pub(crate) fn parse(code: &str) -> Result<(), String> {
    frostlang_parse::parse_program(FILE_NAME, code)
        .map(drop)
        .map_err(|error| error.message().to_string())
}
