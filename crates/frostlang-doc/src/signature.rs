//! Signatures: reading the lines of a `frost signature` fence, and matching their forms to a function's arity.

use std::collections::HashSet;

use frostlang::{Arity, is_identifier_like_and_not_keyword};

use crate::CallForm;

/// Why the code of a signature fence cannot be read: the line at fault, from 0, or `None` for the whole fence, and what is wrong.
pub(crate) struct LineError {
    pub(crate) line: Option<usize>,
    pub(crate) message: String,
}

/// The code of a signature fence read as the path its lines call and the form each line writes,
/// by the rules of the crate's documentation ("The Markdown").
pub(crate) fn read(code: &str) -> Result<(String, Vec<CallForm>), LineError> {
    if code.is_empty() {
        return Err(LineError {
            line: None,
            message: "a signature has at least one line".to_string(),
        });
    }
    let mut path: Option<&str> = None;
    let mut forms: Vec<CallForm> = Vec::new();
    // `split` rather than `lines`, which would drop a blank last line.
    for (index, line) in code.split('\n').enumerate() {
        let fail = |message: String| LineError {
            line: Some(index),
            message,
        };
        let (line_path, form) = read_line(line).map_err(fail)?;
        match path {
            None => path = Some(line_path),
            Some(first) if first != line_path => {
                return Err(fail(format!(
                    "every line of a signature calls the same path: `{first}`, then `{line_path}`"
                )));
            }
            Some(_) => {}
        }
        if forms.contains(&form) {
            return Err(fail(format!(
                "the lines of a signature differ: `{line}` appears twice"
            )));
        }
        forms.push(form);
    }
    let path = path.expect("a signature has at least one line").to_string();
    Ok((path, forms))
}

/// One line of a signature read as the path it calls and the form it writes.
fn read_line(line: &str) -> Result<(&str, CallForm), String> {
    if line.trim().is_empty() {
        return Err("a signature has no blank lines".to_string());
    }
    let malformed = || {
        format!(
            "a signature line is a path, then in parentheses names separated by `, `, the last perhaps a rest, `...name`, \
             as `dig(collection, ...keys)`: not `{line}`"
        )
    };
    let (path, after_path) = line.split_once('(').ok_or_else(malformed)?;
    let list = after_path.strip_suffix(')').ok_or_else(malformed)?;
    if !path.split('.').all(is_identifier_like_and_not_keyword) {
        return Err(format!(
            "a signature line's path is names separated by `.`, none of them a keyword, not `{path}`"
        ));
    }
    let mut names: Vec<&str> = if list.is_empty() {
        Vec::new()
    } else {
        list.split(", ").collect()
    };
    let rest = names
        .last()
        .and_then(|last| last.strip_prefix("..."))
        .map(str::to_string);
    if rest.is_some() {
        names.pop();
    }
    if names.iter().any(|name| name.starts_with("...")) {
        return Err(format!(
            "only the last name of a signature line may be a rest, `...name`: not `{line}`"
        ));
    }
    let mut seen = HashSet::new();
    for name in names.iter().copied().chain(rest.as_deref()) {
        if !is_identifier_like_and_not_keyword(name) {
            return Err(malformed());
        }
        if !seen.insert(name) {
            return Err(format!(
                "a signature line names each argument once: `{name}` appears twice in `{line}`"
            ));
        }
    }
    let form = CallForm {
        parameters: names.into_iter().map(str::to_string).collect(),
        rest,
    };
    Ok((path, form))
}

/// A way the forms of a signature fail to match a function's arity.
pub(crate) enum Misfit<'a> {
    /// A form that does not fit the arity, by the rules [Checking](crate#checking) states.
    Form(&'a CallForm),
    /// No form takes exactly `count` named arguments, followed by a rest if `rest`, as the arity calls for.
    Missing { count: usize, rest: bool },
}

/// Each way `forms` fail to match `arity`, by the rules [Checking](crate#checking) states:
/// the forms' own misfits in order, then any form missing.
pub(crate) fn misfits(forms: &[CallForm], arity: Arity) -> Vec<Misfit<'_>> {
    let fits = |form: &CallForm| {
        let count = form.parameters.len();
        match (arity, &form.rest) {
            (Arity::Exact(n), None) | (Arity::AtLeast(n), Some(_)) => count == n,
            (Arity::Between(low, high), None) => (low..=high).contains(&count),
            (Arity::AtLeast(n), None) => count >= n,
            (Arity::Exact(_) | Arity::Between(..), Some(_)) => false,
        }
    };
    let has_form = |count: usize, rest: bool| {
        forms
            .iter()
            .any(|form| form.parameters.len() == count && form.rest.is_some() == rest)
    };
    let required: Vec<(usize, bool)> = match arity {
        // Every form fits only if each names `n`, and a signature has at least one form.
        Arity::Exact(_) => Vec::new(),
        Arity::Between(low, high) => vec![(low, false), (high, false)],
        Arity::AtLeast(n) => vec![(n, true)],
    };
    let mut misfits: Vec<Misfit> = forms
        .iter()
        .filter(|form| !fits(form))
        .map(Misfit::Form)
        .collect();
    let mut missing: Vec<(usize, bool)> = required
        .into_iter()
        .filter(|&(count, rest)| !has_form(count, rest))
        .collect();
    // `Between(a, a)` asks for the same form twice.
    missing.dedup();
    misfits.extend(
        missing
            .into_iter()
            .map(|(count, rest)| Misfit::Missing { count, rest }),
    );
    misfits
}
