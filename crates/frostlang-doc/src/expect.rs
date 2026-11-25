//! An example's expectation: the trailing `#=` lines of a tested fence (the format is described in the crate's documentation).

use std::num::NonZeroU64;
use std::sync::Arc;

use frostlang::compile::{CompilerOptions, compile_program};
use frostlang::{MapKey, RenderLimits, Value, Vm, VmRuntimeConfiguration};

use crate::{Expectation, Outcome};

/// The prefix of each line of an expectation.
pub(crate) const PREFIX: &str = "#=";

/// A tested example's code and its expectation's Frost source, split apart.
pub(crate) struct SplitExample {
    pub(crate) code: String,
    pub(crate) expectation: Option<String>,
}

/// Splits `text`, a `frost` fence's contents, into its code and the trailing `#=` lines.
/// Errors when `#=` lines are not all at the end.
pub(crate) fn split(text: &str) -> Result<SplitExample, String> {
    let lines: Vec<&str> = text.lines().collect();
    let code_len = lines
        .iter()
        .rposition(|line| !line.starts_with(PREFIX))
        .map_or(0, |last| last + 1);
    let (code_lines, expectation_lines) = lines.split_at(code_len);
    if code_lines.iter().any(|line| line.starts_with(PREFIX)) {
        return Err(format!(
            "`{PREFIX}` lines must be the last lines of an example"
        ));
    }
    let code = code_lines.join("\n").trim_end().to_string();
    let expectation = (!expectation_lines.is_empty()).then(|| {
        expectation_lines
            .iter()
            .map(|line| {
                let rest = &line[PREFIX.len()..];
                rest.strip_prefix(' ').unwrap_or(rest)
            })
            .collect::<Vec<_>>()
            .join("\n")
    });
    Ok(SplitExample { code, expectation })
}

/// Evaluates an expectation's Frost source into the expectation it states.
pub(crate) fn evaluate(source: &str) -> Result<Expectation, String> {
    let output =
        compile_program("expectation", source, CompilerOptions::new()).map_err(|diagnostics| {
            format!(
                "the expectation does not compile: {}",
                diagnostics.render_narrated()
            )
        })?;
    let closure = output
        .code
        .into_closure()
        .expect("a program compiled in no enclosing scope captures nothing");
    // Small limits, so that a mistaken expectation fails rather than hanging the tool reading it,
    // and a print that writes nowhere, since the tool's output is not the expectation's.
    let limits = VmRuntimeConfiguration::default()
        .with_fuel(NonZeroU64::new(10_000))
        .with_max_call_depth(NonZeroU64::new(64))
        .with_print_sink(Arc::new(|_: &str| {}));
    let result = Vm::factory()
        .configuration(limits)
        .build(closure)
        .run()
        .map_err(|error| {
            format!(
                "the expectation raises an error: {}",
                error.into_error().message()
            )
        })?;
    expectation(result.tail())
}

/// What an expectation must be.
const SHAPE: &str = "an expectation is a Map of `result` or `raises`, and perhaps `printed`";

/// The expectation `value` states:
/// a Map holding exactly one of `result` and `raises`, and perhaps `printed`, all of it plain data.
fn expectation(value: &Value) -> Result<Expectation, String> {
    let Value::Map(map) = value else {
        return Err(format!("{SHAPE}, not {}", value.to_debug_string()));
    };
    if let Some(key) = map.keys().find(|key| !is_field(key)) {
        let key = Value::from(key.clone()).to_debug_string();
        return Err(format!("{SHAPE}, not a Map with the key {key}"));
    }
    let outcome = match (map.get_str("result"), map.get_str("raises")) {
        (Some(result), None) if is_plain_data(result) => Outcome::Result(result.clone()),
        (Some(_), None) => {
            return Err("an expected `result` is plain data: no Functions or Opaques".to_string());
        }
        (None, Some(raises)) => Outcome::Raises(read_fragments(raises)?),
        (Some(_), Some(_)) => return Err(format!("{SHAPE}: not both `result` and `raises`")),
        (None, None) => return Err(format!("{SHAPE}: one of `result` and `raises` is needed")),
    };
    let printed = map.get_str("printed").map(read_printed).transpose()?;
    Ok(Expectation { outcome, printed })
}

fn is_field(key: &MapKey) -> bool {
    matches!(key, MapKey::String(name) if ["result", "raises", "printed"].contains(&name.as_str()))
}

/// `raises`: a fragment of the error's message, or a nonempty Array of them, none blank.
fn read_fragments(raises: &Value) -> Result<Vec<String>, String> {
    const FORM: &str = "`raises` is a String, or a nonempty Array of Strings, none of them blank";
    let fragments = match raises {
        Value::String(fragment) => vec![fragment.as_str().to_string()],
        Value::Array(fragments) => fragments
            .iter()
            .map(|fragment| match fragment {
                Value::String(fragment) => Ok(fragment.as_str().to_string()),
                _ => Err(FORM.to_string()),
            })
            .collect::<Result<_, _>>()?,
        _ => return Err(FORM.to_string()),
    };
    if fragments.is_empty() || fragments.iter().any(|fragment| fragment.trim().is_empty()) {
        return Err(FORM.to_string());
    }
    Ok(fragments)
}

/// `printed`: an Array of the text of each `print`.
fn read_printed(printed: &Value) -> Result<Vec<String>, String> {
    const FORM: &str = "`printed` is an Array of Strings";
    let Value::Array(texts) = printed else {
        return Err(FORM.to_string());
    };
    texts
        .iter()
        .map(|text| match text {
            Value::String(text) => Ok(text.as_str().to_string()),
            _ => Err(FORM.to_string()),
        })
        .collect()
}

fn is_plain_data(value: &Value) -> bool {
    match value {
        Value::Null
        | Value::Bool(_)
        | Value::Int(_)
        | Value::Float(_)
        | Value::String(_)
        | Value::Bytes(_) => true,
        Value::Array(elements) => elements.iter().all(is_plain_data),
        Value::Map(map) => map.values().all(is_plain_data),
        Value::NativeFunction(_) | Value::Closure(_) | Value::Opaque(_) => false,
    }
}

/// An expectation's Frost source, on one line, as in `{result: 4}`.
pub(crate) fn source(expect: &Expectation) -> String {
    let outcome = match &expect.outcome {
        Outcome::Result(value) => format!("result: {}", literal(value)),
        Outcome::Raises(fragments) => match fragments.as_slice() {
            [fragment] => format!("raises: {}", string_literal(fragment)),
            _ => format!("raises: {}", string_array_literal(fragments)),
        },
    };
    match &expect.printed {
        Some(printed) => format!("{{{outcome}, printed: {}}}", string_array_literal(printed)),
        None => format!("{{{outcome}}}"),
    }
}

/// `value` as Frost source.
/// Unlimited, since a cut rendering would not read back as the same value.
/// An expectation read from Markdown is no deeper than its source text nests;
/// one built in Rust is as deep as its builder made it.
fn literal(value: &Value) -> String {
    value.to_debug_string_within(RenderLimits::UNLIMITED)
}

fn string_literal(text: &str) -> String {
    literal(&Value::from(text))
}

fn string_array_literal(texts: &[String]) -> String {
    let texts: Vec<Value> = texts
        .iter()
        .map(|text| Value::from(text.as_str()))
        .collect();
    literal(&Value::from(texts))
}
