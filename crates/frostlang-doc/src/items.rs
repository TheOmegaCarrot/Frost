//! The items of a live module: what its documentation must and may name, and what kind of value each is.

#[cfg(test)]
mod globals_tests;

use std::collections::{BTreeMap, BTreeSet};

use frostlang::bytecode::GLOBAL_NAMES;
use frostlang::{Arity, MapKey, Value};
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
    /// Whether an item of this kind must have an entry.
    fn needs_entry(self) -> bool {
        matches!(self, Self::Function | Self::Opaque)
    }
}

/// The paths within a module that its documentation may name, and those it must.
#[derive(Default)]
pub(crate) struct Items {
    // Every leaf and namespace Map, with its kind and, for a Function, its arity.
    // In the union of several configurations, an item that differs among them is the first's, kind and arity together.
    items: BTreeMap<String, Item>,
    // The Function and Opaque leaves: the items that must have an entry, in any configuration.
    required: BTreeSet<String>,
    // The namespace Maps, in any configuration:
    // a type named like one, such as a closure bundle the module holds, has its members checked against its keys.
    namespaces: BTreeSet<String>,
}

/// What one configuration holds at a path: an item of one [`ItemKind`], a Function with its arity.
#[derive(Clone, Copy)]
enum Item {
    Function(Arity),
    Opaque,
    Constant,
    Namespace,
}

impl Item {
    fn of(value: &Value) -> Self {
        match value {
            Value::NativeFunction(function) => Self::Function(function.arity()),
            Value::Closure(closure) => Self::Function(closure.arity()),
            Value::Opaque(_) => Self::Opaque,
            Value::Map(_) => Self::Namespace,
            _ => Self::Constant,
        }
    }

    fn kind(self) -> ItemKind {
        match self {
            Self::Function(_) => ItemKind::Function,
            Self::Opaque => ItemKind::Opaque,
            Self::Constant => ItemKind::Constant,
            Self::Namespace => ItemKind::Namespace,
        }
    }

    fn arity(self) -> Option<Arity> {
        match self {
            Self::Function(arity) => Some(arity),
            Self::Opaque | Self::Constant | Self::Namespace => None,
        }
    }
}

impl Items {
    /// The items of a module whose content is `content`.
    /// A Map is a namespace, whose keys are items in turn; anything else is a leaf.
    pub(crate) fn of_content(content: &Value) -> Self {
        let mut items = Self::default();
        items.add_content(None, content);
        items
    }

    /// The globals: the functions every script may call without importing anything.
    pub(crate) fn globals() -> Self {
        let mut items = Self::default();
        for &name in GLOBAL_NAMES {
            let value = frostlang::global(name).expect("every global name has a value");
            items.insert(name.to_string(), Item::of(&value));
        }
        items
    }

    /// Adds the items of `other`, for checking against the union of several configurations.
    pub(crate) fn add(&mut self, other: Self) {
        for (path, item) in other.items {
            self.items.entry(path).or_insert(item);
        }
        self.required.extend(other.required);
        self.namespaces.extend(other.namespaces);
    }

    fn insert(&mut self, path: String, item: Item) {
        let kind = item.kind();
        if kind.needs_entry() {
            self.required.insert(path.clone());
        }
        if kind == ItemKind::Namespace {
            self.namespaces.insert(path.clone());
        }
        self.items.insert(path, item);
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
            self.insert(path, Item::of(value));
        }
    }

    /// The kind of the item at `path`, if there is one.
    pub(crate) fn kind(&self, path: &str) -> Option<ItemKind> {
        self.items.get(path).map(|item| item.kind())
    }

    /// The arity of the Function at `path`, if there is one.
    pub(crate) fn arity(&self, path: &str) -> Option<Arity> {
        self.items.get(path).and_then(|item| item.arity())
    }

    /// Whether an entry at `path`, a member of the type `member_of` if any, names nothing.
    /// A member of a type not named like a namespace Map is never checked here:
    /// such a type is a kind of value the module's functions deal in, such as a closure bundle one returns, checked through examples and links.
    pub(crate) fn names_nothing(&self, path: &str, member_of: Option<&str>) -> bool {
        match member_of {
            Some(type_name) if !self.namespaces.contains(type_name) => false,
            _ => !self.items.contains_key(path),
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
