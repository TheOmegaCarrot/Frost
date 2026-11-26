//! The items of a live module: what its documentation must and may name, and what kind of value each is.

use std::collections::{BTreeMap, BTreeSet};

use frostlang::{MapKey, Value};
use serde::Serialize;

/// What kind of value an item of a module is, as the live module holds it.
///
/// Its Frost form is its name in snake case, as `'function'`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// A Function.
    Function,
    /// An Opaque.
    Opaque,
    /// Any other value but a Map, such as an Int or a String.
    Constant,
    /// A Map, whose keys are items in turn.
    Namespace,
}

impl ItemKind {
    /// The kind of `value`.
    fn of(value: &Value) -> Self {
        match value {
            Value::NativeFunction(_) | Value::Closure(_) => Self::Function,
            Value::Opaque(_) => Self::Opaque,
            Value::Map(_) => Self::Namespace,
            _ => Self::Constant,
        }
    }

    /// Whether an item of this kind must have an entry.
    fn needs_entry(self) -> bool {
        matches!(self, Self::Function | Self::Opaque)
    }
}

/// The paths within a module that its documentation may name, and those it must.
#[derive(Default)]
pub(crate) struct Items {
    // Every leaf and namespace Map, with its kind.
    // In the union of several configurations, an item whose kind differs among them has the first's.
    kinds: BTreeMap<String, ItemKind>,
    // The Function and Opaque leaves: the items that must have an entry, in any configuration.
    required: BTreeSet<String>,
    // The namespace Maps, in any configuration:
    // a type named like one, such as a closure bundle the module holds, has its members checked against its keys.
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
        let mut items = Self::default();
        for name in names {
            items.insert(name.to_string(), ItemKind::Function);
        }
        items
    }

    /// Adds the items of `other`, for checking against the union of several configurations.
    pub(crate) fn add(&mut self, other: Self) {
        for (path, kind) in other.kinds {
            self.kinds.entry(path).or_insert(kind);
        }
        self.required.extend(other.required);
        self.namespaces.extend(other.namespaces);
    }

    fn insert(&mut self, path: String, kind: ItemKind) {
        if kind.needs_entry() {
            self.required.insert(path.clone());
        }
        if kind == ItemKind::Namespace {
            self.namespaces.insert(path.clone());
        }
        self.kinds.insert(path, kind);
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
            self.add_content(Some(&path), value);
            self.insert(path, ItemKind::of(value));
        }
    }

    /// The kind of the item at `path`, if there is one.
    pub(crate) fn kind(&self, path: &str) -> Option<ItemKind> {
        self.kinds.get(path).copied()
    }

    /// Whether an entry at `path`, a member of the type `member_of` if any, names nothing.
    /// A member of a type not named like a namespace Map is never checked here:
    /// such a type is a kind of value the module's functions deal in, such as a closure bundle one returns, checked through examples and links.
    pub(crate) fn names_nothing(&self, path: &str, member_of: Option<&str>) -> bool {
        match member_of {
            Some(type_name) if !self.namespaces.contains(type_name) => false,
            _ => !self.kinds.contains_key(path),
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
