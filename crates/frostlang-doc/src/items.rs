//! The items of a live module: what its documentation must and may name.

use std::collections::BTreeSet;

use frostlang::{MapKey, Value};

/// The paths within a module that its documentation may name, and those it must.
#[derive(Default)]
pub(crate) struct Items {
    // Every leaf and namespace Map.
    known: BTreeSet<String>,
    // The Function and Opaque leaves: the items that must have an entry.
    required: BTreeSet<String>,
    // The namespace Maps: a type named like one, such as a closure bundle the module holds, has its members checked against its keys.
    namespaces: BTreeSet<String>,
}

impl Items {
    /// The items of a module whose content is `content`.
    /// A Map is a namespace, whose keys are items in turn; anything else is a leaf.
    pub(crate) fn of_content(content: &Value) -> Self {
        let mut items = Self::default();
        items.add_content(None, content);
        items
    }

    /// Items named `names`, each a Function.
    pub(crate) fn of_functions<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        let known: BTreeSet<String> = names.into_iter().map(str::to_string).collect();
        Self {
            required: known.clone(),
            known,
            namespaces: BTreeSet::new(),
        }
    }

    /// Adds the items of `other`, for checking against the union of several configurations.
    pub(crate) fn add(&mut self, other: Self) {
        self.known.extend(other.known);
        self.required.extend(other.required);
        self.namespaces.extend(other.namespaces);
    }

    fn add_content(&mut self, prefix: Option<&str>, value: &Value) {
        let Value::Map(map) = value else {
            return;
        };
        for (key, value) in map {
            // Only a String key can be named by a path.
            let MapKey::String(key) = key else {
                continue;
            };
            let path = match prefix {
                Some(prefix) => format!("{prefix}.{}", key.as_str()),
                None => key.as_str().to_string(),
            };
            match value {
                Value::Map(_) => {
                    self.add_content(Some(&path), value);
                    self.namespaces.insert(path.clone());
                }
                Value::NativeFunction(_) | Value::Closure(_) | Value::Opaque(_) => {
                    self.required.insert(path.clone());
                }
                _ => {}
            }
            self.known.insert(path);
        }
    }

    /// Whether an entry at `path`, a member of the type `member_of` if any, names nothing.
    /// A member of a type not named like a namespace Map is never checked here:
    /// such a type is a kind of value the module's functions deal in, such as a closure bundle one returns, checked through examples and links.
    pub(crate) fn names_nothing(&self, path: &str, member_of: Option<&str>) -> bool {
        match member_of {
            Some(type_name) if !self.namespaces.contains(type_name) => false,
            _ => !self.known.contains(path),
        }
    }

    /// Whether `path` is a namespace Map of the module.
    pub(crate) fn has_namespace(&self, path: &str) -> bool {
        self.namespaces.contains(path)
    }

    /// The items that must have an entry, but whose paths are not among `documented`.
    pub(crate) fn undocumented<'a>(
        &'a self,
        documented: &'a BTreeSet<&str>,
    ) -> impl Iterator<Item = &'a str> {
        self.required
            .iter()
            .map(String::as_str)
            .filter(|path| !documented.contains(path))
    }
}
