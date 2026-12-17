//! The Frost-data backend: a [`DocSet`] as the source of a Frost module holding its Frost form.

use frostlang::RenderLimits;

use crate::DocSet;

/// The source of a Frost module whose one export, `docs`, is `set`'s Frost form, as [`frostlang::to_value`] gives it:
/// `export def docs = `, the form as one compact Frost literal, and a newline.
///
/// A script that imports the module reads the documentation as data: `import(..).docs` equals the set's Frost form.
/// The source is one line, since the literal's Strings escape their newlines.
pub fn render(set: &DocSet) -> String {
    let docs = frostlang::to_value(set).expect("a doc set's Frost form is plain data");
    // Plain data, with no Function or Opaque, renders as the Frost literal of itself;
    // without limits, nothing in it is cut short. The top level is a Map, so every String
    // is nested, and quoted. Compact, not pretty: the module is for scripts, not readers,
    // and indentation would multiply its size.
    let literal = docs.to_frost_string_within(RenderLimits::UNLIMITED);
    format!("export def docs = {literal}\n")
}
