use std::{borrow::Borrow, collections::BTreeMap, marker::PhantomData, sync::Arc};

use crate::native::NativeDef;
use crate::{
    FrostError, MapKey, MarkdownSource, Value, ValueMap,
    core::util::identifier::is_identifier_like_and_not_keyword,
};

use super::{ChildVmFactory, Vm};

// White-box tests for the `import` module.
#[cfg(test)]
mod builder_tests;
#[cfg(test)]
mod resolve_tests;

/// Opaque identity of a loaded module, assigned by whichever resolver loaded it.
///
/// The runtime carries a `ModuleId` but never interprets one:
/// its format belongs to the resolver that produced it.
/// A resolver handed an id it does not recognize should treat it as foreign
/// rather than guess at its meaning.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleId(Arc<str>);

impl ModuleId {
    /// Wraps a resolver-assigned identity.
    pub fn new(id: impl Into<Arc<str>>) -> Self {
        Self(id.into())
    }

    /// The identity as the assigning resolver wrote it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ModuleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for ModuleId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for ModuleId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

/// What a resolver is given for one import: who is importing, and the means to
/// build the [`Vm`] an imported module runs in.
///
/// Borrowed from the importing Vm for the duration of the call:
/// a resolver may use it while resolving, but cannot retain it.
#[derive(Debug)]
pub struct ImportCtx<'vm> {
    factory: ChildVmFactory,
    importing: Option<ModuleId>,
    _vm: PhantomData<&'vm Vm>,
}

impl ImportCtx<'_> {
    pub(super) fn new(factory: ChildVmFactory, importing: Option<ModuleId>) -> Self {
        Self {
            factory,
            importing,
            _vm: PhantomData,
        }
    }

    /// A factory for the Vm an imported module runs in.
    pub fn child_factory(&self) -> ChildVmFactory {
        self.factory.clone()
    }

    /// The identity of the module performing this import,
    /// or `None` when the importing script was given none (see [`Vm::with_module_id`]).
    pub fn importing_module(&self) -> Option<&ModuleId> {
        self.importing.as_ref()
    }
}

/// Resolves module specifications that the import registry does not claim.
/// Registering one is a capability grant; see [`Importer`].
///
/// Implementors own **caching** and **cycle detection**, where applicable.
/// Both belong here because only the resolver knows module identity:
/// one spec may name different modules for different importers,
/// and different specs may name the same module.
/// The runtime caches nothing,
/// so a resolver that does not cache re-runs a module on every import,
/// and one that does not track what it is already loading recurses until
/// [`max_import_depth`](super::VmRuntimeConfiguration::max_import_depth) stops it.
pub trait ImportResolver: std::fmt::Debug + Send + Sync {
    /// Attempt to resolve `module_spec`, which is what the importing script passed to `import`.
    ///
    /// `Ok(Some)` produces the value the importing script receives.
    /// `Ok(None)` means this resolver does not claim the spec, and the next resolver is queried.
    /// `Err` means the spec was claimed but failed to load;
    /// it propagates to the importing script and no further resolvers are queried.
    fn resolve(&self, ctx: &ImportCtx, module_spec: &str) -> Result<Option<Value>, FrostError>;
}

/// The resolver behind Frost's `import`: maps an import specification to a [`Value`].
/// Build one with [`ImporterBuilder`]; the [`Default`] is empty (every import fails).
///
/// # Imports are the capability boundary
///
/// An `Importer` is the whole of what a script can reach beyond the language's own globals.
/// A [`Stdlib`] module, an [`Extension`], a [`HostComponent`], and whatever an [`ImportResolver`]
/// serves differ only in how the content arrives:
/// each ends in native Rust functions, which may do anything.
///
/// The default is no capabilities: a default [`ImporterBuilder`] yields an `Importer` that
/// resolves nothing.
/// What is registered is therefore the answer to "what may a script do".
///
/// Resource limits are a separate concern and not a substitute;
/// see [`VmRuntimeConfiguration`](super::VmRuntimeConfiguration).
#[derive(Debug, Default)]
pub struct Importer {
    // The tree of importable modules, including the stdlib, any extensions, and host-provided functionality.
    registry: Arc<BTreeMap<String, Value>>,
    // The modules of the registry, one by one, in path order.
    modules: Arc<[RegisteredModule]>,
    // The resolver sequence
    resolvers: Arc<[Arc<dyn ImportResolver>]>,
}

/// One module of an [`Importer`]'s registry, as [`Importer::modules`] lists them:
/// a [`StdlibModule`], an [`Extension`], or a [`HostComponent`].
#[derive(Debug, Clone)]
pub struct RegisteredModule {
    path: String,
    content: Value,
    docs: Box<[MarkdownSource]>,
}

impl RegisteredModule {
    /// The path a script imports the module by: `std.math`, `ext.uuid`, or a host component's name.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The value a script receives from importing the module.
    pub fn content(&self) -> &Value {
        &self.content
    }

    /// The module's documentation for script authors, empty if it has none
    /// (see [`Extension::with_docs`]).
    pub fn docs(&self) -> &[MarkdownSource] {
        &self.docs
    }
}

/// Builds an [`Importer`] from an import registry and dynamic import resolvers.
/// Begin with [`new`](Self::new); finish with [`build`](Self::build).
///
/// Everything registered here is a capability grant; see [`Importer`].
#[derive(Debug)]
pub struct ImporterBuilder {
    // Partial registry
    registry: BTreeMap<String, Value>,
    // The registry's modules so far, keyed by path, for `Importer::modules`.
    // Every method adding to or replacing part of `registry` updates this too, so that the listing describes exactly what scripts can import.
    modules: BTreeMap<String, RegisteredModule>,
    // Growing list of resolvers
    resolvers: Vec<Arc<dyn ImportResolver>>,
}

// Basic type the ImporterBuilder uses to build up the registry
#[derive(Debug)]
struct Module {
    name: String,
    content: Value,
    // A boxed slice rather than a `Vec`, so that rejections carrying a module back stay small.
    docs: Box<[MarkdownSource]>,
}

impl Module {
    fn new(name: String, content: Value) -> Self {
        Self {
            name,
            content,
            docs: Box::default(),
        }
    }
}

/// One standard-library module, such as the one imported as `std.math`.
/// A [`Stdlib`] is a collection of them.
///
/// Each module has its own constructor, which takes that module's options.
// Intentionally not constructible outside this crate: the `std` namespace is the runtime's.
#[derive(Debug)]
pub struct StdlibModule(Module);

impl StdlibModule {
    /// A builder for the module imported as `std.{name}`.
    pub(crate) fn builder(name: &'static str) -> ComponentBuilder<Self> {
        ComponentBuilder::new(
            "standard library module",
            Some("std"),
            name.to_string(),
            Self,
        )
    }

    /// The name this module registers under (imported as `std.{name}`).
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// The module's content: the value a script receives from `import('std.{name}')`.
    pub fn content(&self) -> &Value {
        &self.0.content
    }

    /// Returns this module documented by `docs`, replacing any documentation it had,
    /// as [`Extension::with_docs`] does.
    #[must_use]
    pub(crate) fn with_docs(mut self, docs: impl IntoIterator<Item = MarkdownSource>) -> Self {
        self.0.docs = docs.into_iter().collect();
        self
    }

    /// The module's documentation for script authors: its own document, and perhaps one for each namespace
    /// documented in a document of its own (see the [`docs`](crate::docs) module).
    pub fn docs(&self) -> &[MarkdownSource] {
        &self.0.docs
    }
}

/// The standard library a host chooses to provide, module by module,
/// installed with [`ImporterBuilder::with_stdlib`].
///
/// Begin with a preset, such as [`contained`](Self::contained) or [`complete`](Self::complete),
/// or with [`new`](Self::new), which provides no modules.
/// Add further modules, from [`stdlib`](crate::stdlib), with [`with_module`](Self::with_module).
/// Every module is a capability grant; see [`Importer`].
#[derive(Debug, Default)]
pub struct Stdlib {
    modules: Vec<StdlibModule>,
}

impl Stdlib {
    /// A standard library with no modules.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `module`.
    /// A module whose name is already present is rejected with a [`StdlibError`]
    /// handing this library and the module back unchanged.
    pub fn with_module(mut self, module: StdlibModule) -> Result<Self, StdlibError> {
        if self
            .modules
            .iter()
            .any(|present| present.name() == module.name())
        {
            return Err(StdlibError(self, module));
        }
        self.modules.push(module);
        Ok(self)
    }

    /// The modules added so far, in the order they were added.
    pub fn modules(&self) -> &[StdlibModule] {
        &self.modules
    }
}

/// Rejection from [`Stdlib::with_module`]: a module of the same name is already
/// present. Carries the untouched library and the rejected module back.
#[derive(Debug, thiserror::Error)]
#[error("standard library module `{}` is already present", .1.name())]
pub struct StdlibError(Stdlib, StdlibModule);

impl StdlibError {
    /// Recovers the library and the rejected module.
    pub fn into_parts(self) -> (Stdlib, StdlibModule) {
        (self.0, self.1)
    }
}

/// Third-party library module, registerable within the import registry.
/// Always has its content placed under the `ext` path for importing.
/// For example, an `Extension` named `sqlite` will have its content importable as
/// `import('ext.sqlite')`.
#[derive(Debug)]
pub struct Extension(Module);

/// A rejected name for an [`Extension`] or [`HostComponent`]: not identifier-like, or a Frost keyword.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "invalid component name {0:?}: names must be identifier-like and must not be a Frost keyword"
)]
pub struct InvalidComponentName(String);

impl InvalidComponentName {
    /// The rejected name.
    pub fn invalid_name(&self) -> &str {
        &self.0
    }
}

impl Extension {
    /// Returns this extension under a new `name`, validated as in [`new`](Self::new).
    /// The way to resolve a collision reported by [`ImporterBuilder::with_extension`].
    pub fn rename(mut self, name: impl Into<String>) -> Result<Self, InvalidComponentName> {
        let name = name.into();
        if is_identifier_like_and_not_keyword(&name) {
            self.0.name = name;
            Ok(self)
        } else {
            Err(InvalidComponentName(name))
        }
    }

    /// The name this extension registers under (imported as `ext.{name}`).
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// Returns this extension documented by `docs`, replacing any documentation it had:
    /// its own document, and perhaps one for each namespace documented in a document of its own.
    /// See the [`docs`](crate::docs) module.
    #[must_use]
    pub fn with_docs(mut self, docs: impl IntoIterator<Item = MarkdownSource>) -> Self {
        self.0.docs = docs.into_iter().collect();
        self
    }

    /// The extension's documentation for script authors, empty if it has none (see [`with_docs`](Self::with_docs)).
    pub fn docs(&self) -> &[MarkdownSource] {
        &self.0.docs
    }

    /// Construct a new Extension.
    /// `name` must be a string that adheres to Frost's identifier rules. This includes forbidding
    /// Frost keywords being used as `Extension` names.
    /// `content` may be any Frost Value, but is generally a nested Map structure.
    pub fn new(name: impl Into<String>, content: Value) -> Result<Self, InvalidComponentName> {
        let name = name.into();
        if is_identifier_like_and_not_keyword(&name) {
            Ok(Self(Module::new(name, content)))
        } else {
            Err(InvalidComponentName(name))
        }
    }

    /// A builder for an extension named `name`, whose content is a Map built
    /// entry by entry:
    ///
    /// ```
    /// use frostlang::{Extension, Value, frost_fn};
    ///
    /// #[frost_fn]
    /// fn area(width: f64, height: f64) -> f64 {
    ///     width * height
    /// }
    ///
    /// #[frost_fn]
    /// fn to_cm(inches: f64) -> f64 {
    ///     inches * 2.54
    /// }
    ///
    /// fn extension(with_units: bool) -> Extension {
    ///     Extension::builder("geometry")
    ///         .function(area_frost())
    ///         .value("full_turn", Value::Int(360))
    ///         .with_if(with_units, |extension| {
    ///             extension.module("units", |units| units.function(to_cm_frost()))
    ///         })
    ///         .build()
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// If `name` is not a valid name, as for [`new`](Self::new). Take a name
    /// known only at runtime through `new`.
    pub fn builder(name: impl Into<String>) -> ExtensionBuilder {
        ComponentBuilder::new("extension", Some("ext"), name.into(), Extension)
    }
}

/// Builds an [`Extension`]; see [`ComponentBuilder`].
pub type ExtensionBuilder = ComponentBuilder<Extension>;

/// Builds a [`HostComponent`]; see [`ComponentBuilder`].
pub type HostComponentBuilder = ComponentBuilder<HostComponent>;

/// Builds an [`Extension`] or a [`HostComponent`], or a module nested in one,
/// entry by entry; made by [`Extension::builder`] or
/// [`HostComponent::builder`].
///
/// A script reaches each entry by its key, as in `ext.geometry.area`, so a key
/// is a Frost identifier and not a keyword. A nested module is built with the
/// same methods, so a group, a function adding entries to a builder, works at
/// any level, and one generic over `T` works for either kind:
///
/// ```
/// use frostlang::{ComponentBuilder, Extension, HostComponent, Value};
///
/// fn versioned<T>(component: ComponentBuilder<T>) -> ComponentBuilder<T> {
///     component.value("version", Value::Int(2))
/// }
///
/// let extension = Extension::builder("tools").with(versioned).build();
/// let component = HostComponent::builder("app").with(versioned).build();
/// ```
///
/// Every method panics on an entry that cannot be added, since a component's
/// entries are fixed in its code.
#[derive(Debug)]
#[must_use = "a component builder does nothing until built"]
pub struct ComponentBuilder<T> {
    /// The kind of component, as messages name it, such as `extension`.
    kind: &'static str,
    /// The component's name, or a nested module's path within it, as in
    /// `geometry.units`, for messages.
    name: String,
    /// The import path of the module being built, as in
    /// `ext.geometry.units`, which names the functions placed in it.
    path: String,
    entries: ValueMap,
    /// Makes the component from its name and content.
    make: fn(Module) -> T,
}

impl<T> ComponentBuilder<T> {
    /// A builder for the `kind` of component named `name`, imported under
    /// `root` if any, and made by `make`. Panics if `name` is invalid.
    fn new(kind: &'static str, root: Option<&str>, name: String, make: fn(Module) -> T) -> Self {
        if !is_identifier_like_and_not_keyword(&name) {
            panic!("{}", InvalidComponentName(name));
        }
        let path = match root {
            Some(root) => format!("{root}.{name}"),
            None => name.clone(),
        };
        Self {
            kind,
            name,
            path,
            entries: ValueMap::new(),
            make,
        }
    }

    /// Adds the function `definition` defines, keyed by its
    /// [`base_name`](NativeDef::base_name), and named by the path it is
    /// imported by: in the `units` module of the extension `geometry`, a
    /// function with base name `to_cm` is named `ext.geometry.units.to_cm`.
    ///
    /// The name is fixed when the function is built, so renaming the
    /// component afterwards, as by [`Extension::rename`], leaves it as built.
    ///
    /// # Panics
    ///
    /// If the key is taken, as for [`value`](Self::value).
    pub fn function(self, definition: NativeDef) -> Self {
        let key = definition.base_name();
        let function = definition.build_named(format!("{}.{key}", self.path));
        self.value(key, function)
    }

    /// Adds `value`, keyed `key`.
    ///
    /// # Panics
    ///
    /// If `key` is not a Frost identifier, is a keyword, or already keys an
    /// entry.
    pub fn value(mut self, key: impl Into<String>, value: Value) -> Self {
        let key = key.into();
        assert!(
            is_identifier_like_and_not_keyword(&key),
            "{} `{}` cannot key an entry {key:?}: a key is a Frost identifier, not a keyword",
            self.kind,
            self.name
        );
        let previous = self.entries.insert(MapKey::from(key.as_str()), value);
        assert!(
            previous.is_none(),
            "{} `{}` already has an entry keyed `{key}`",
            self.kind,
            self.name
        );
        self
    }

    /// Adds the module that `module` builds, keyed `key`: a Map of its own
    /// entries.
    ///
    /// # Panics
    ///
    /// If `key` is invalid or taken, as for [`value`](Self::value).
    pub fn module(self, key: impl Into<String>, module: impl FnOnce(Self) -> Self) -> Self {
        let key = key.into();
        let nested = module(Self {
            kind: self.kind,
            name: format!("{}.{key}", self.name),
            path: format!("{}.{key}", self.path),
            entries: ValueMap::new(),
            make: self.make,
        });
        self.value(key, Value::from(nested.entries))
    }

    /// Adds the entries of `group`, which takes the builder and returns it
    /// with them.
    pub fn with(self, group: impl FnOnce(Self) -> Self) -> Self {
        group(self)
    }

    /// Adds the entries of `group`, as [`with`](Self::with) does, only when
    /// `condition` holds.
    pub fn with_if(self, condition: bool, group: impl FnOnce(Self) -> Self) -> Self {
        if condition { group(self) } else { self }
    }

    /// The component, whose content is a Map of the entries.
    pub fn build(self) -> T {
        (self.make)(Module::new(self.name, Value::from(self.entries)))
    }
}

/// A host-defined import registry component.
/// Intended for use by a host application to provide their own application-specific functionality to scripts.
/// A host component is added to the top-level of the import registry.
#[derive(Debug)]
pub struct HostComponent(Module);

impl HostComponent {
    /// Returns this component under a new `name`, validated as in [`new`](Self::new).
    /// The way to resolve a rejection reported by [`ImporterBuilder::with_component`].
    pub fn rename(mut self, name: impl Into<String>) -> Result<Self, InvalidComponentName> {
        let name = name.into();
        if is_identifier_like_and_not_keyword(&name) {
            self.0.name = name;
            Ok(self)
        } else {
            Err(InvalidComponentName(name))
        }
    }

    /// The top-level name this component registers under.
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// Returns this component documented by `docs`, replacing any documentation it had,
    /// as [`Extension::with_docs`] does.
    #[must_use]
    pub fn with_docs(mut self, docs: impl IntoIterator<Item = MarkdownSource>) -> Self {
        self.0.docs = docs.into_iter().collect();
        self
    }

    /// The component's documentation for script authors, empty if it has none.
    pub fn docs(&self) -> &[MarkdownSource] {
        &self.0.docs
    }

    /// Construct a new HostComponent.
    /// `name` must be a string that adheres to Frost's identifier rules. This includes forbidding
    /// Frost keywords being used as `HostComponent` names.
    /// `content` may be any Frost Value, but is generally a nested Map structure.
    pub fn new(name: impl Into<String>, content: Value) -> Result<Self, InvalidComponentName> {
        let name = name.into();
        if is_identifier_like_and_not_keyword(&name) {
            Ok(Self(Module::new(name, content)))
        } else {
            Err(InvalidComponentName(name))
        }
    }

    /// A builder for a host component named `name`, whose content is a Map
    /// built entry by entry, as an [`Extension::builder`]'s is.
    ///
    /// # Panics
    ///
    /// If `name` is not a valid name, as for [`new`](Self::new). Take a name
    /// known only at runtime through `new`.
    pub fn builder(name: impl Into<String>) -> HostComponentBuilder {
        ComponentBuilder::new("host component", None, name.into(), HostComponent)
    }
}

/// Rejection from [`ImporterBuilder::with_component`]: the component's name is
/// not claimable. Carries the untouched builder and the rejected component back
/// so the caller can [`rename`](HostComponent::rename) and retry.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum HostComponentError {
    /// The name is reserved for the runtime (`std`, `ext`) and can never be claimed.
    #[error("component name `{}` is reserved", .1.name())]
    ReservedName(ImporterBuilder, HostComponent),
    /// The name was already claimed by an earlier registration.
    #[error("component name `{}` is already registered", .1.name())]
    NameCollision(ImporterBuilder, HostComponent),
}

impl HostComponentError {
    /// Recovers the builder and the rejected component, whatever the reason.
    pub fn into_parts(self) -> (ImporterBuilder, HostComponent) {
        match self {
            Self::ReservedName(builder, component) | Self::NameCollision(builder, component) => {
                (builder, component)
            }
        }
    }
}

impl Default for ImporterBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Rejection from [`ImporterBuilder::with_extension`]: the name is already
/// claimed under `ext`. Carries the untouched builder and the rejected
/// extension back so the caller can [`rename`](Extension::rename) and retry.
#[derive(Debug, thiserror::Error)]
#[error("extension name `{}` is already registered", .1.name())]
pub struct ExtensionError(ImporterBuilder, Extension);

impl ExtensionError {
    /// Recovers the builder and the rejected extension.
    pub fn into_parts(self) -> (ImporterBuilder, Extension) {
        (self.0, self.1)
    }
}

impl ImporterBuilder {
    /// A builder with an empty registry and no dynamic resolvers.
    pub fn new() -> ImporterBuilder {
        Self {
            registry: BTreeMap::new(),
            modules: BTreeMap::new(),
            resolvers: Vec::new(),
        }
    }

    /// Records `module`, registered at `path`, for [`Importer::modules`].
    fn record(&mut self, path: String, module: &Module) {
        let registered = RegisteredModule {
            path: path.clone(),
            content: module.content.clone(),
            docs: module.docs.clone(),
        };
        self.modules.insert(path, registered);
    }

    /// Registers `extension` under `ext` (imported as `ext.{name}`).
    /// A name already claimed under `ext` is rejected with an [`ExtensionError`]
    /// handing the builder and the extension back unchanged.
    /// Imports under `ext` are a part of the import registry.
    // The rejection hands the whole builder back by design, as the success does, so the `Result` is large either way.
    // Boxing would only add an allocation.
    #[allow(clippy::result_large_err)]
    pub fn with_extension(mut self, extension: Extension) -> Result<Self, ExtensionError> {
        // Extensions live under the `ext` namespace: a Map of extension-name -> content.
        let key = MapKey::from(extension.name());

        if let Some(Value::Map(ext)) = self.registry.get("ext")
            && ext.contains_key(&key)
        {
            return Err(ExtensionError(self, extension));
        }

        // Take the `ext` submap (or start one), insert, and put it back. The builder
        // holds the only reference to it, so `into_map` steals rather than copies.
        let mut ext = match self.registry.remove("ext") {
            Some(Value::Map(ext)) => ext.into_map(),
            None => ValueMap::new(),
            Some(_) => unreachable!("the `ext` registry entry is always a Map"),
        };
        self.record(format!("ext.{}", extension.name()), &extension.0);
        ext.insert(key, extension.0.content);
        self.registry
            .insert("ext".to_string(), Value::Map(ext.into()));
        Ok(self)
    }

    /// Registers `component` at a top-level name (imported as `{name}`).
    /// `std` and `ext` are reserved; a reserved or already-claimed name is
    /// rejected with a [`HostComponentError`] handing the builder and the
    /// component back unchanged.
    /// These components are a part of the import registry.
    // Large by design, as for `with_extension`.
    #[allow(clippy::result_large_err)]
    pub fn with_component(mut self, component: HostComponent) -> Result<Self, HostComponentError> {
        // Reservation is by *name*, not by presence,
        // so it holds regardless of whether `std`/`ext` are populated yet.
        let name = component.name();
        if name == "std" || name == "ext" {
            return Err(HostComponentError::ReservedName(self, component));
        }
        if self.registry.contains_key(name) {
            return Err(HostComponentError::NameCollision(self, component));
        }

        self.record(component.0.name.clone(), &component.0);
        self.registry.insert(component.0.name, component.0.content);
        Ok(self)
    }

    /// Installs the standard library into `std`, replacing any already present.
    /// The stdlib is a part of the import registry.
    pub fn with_stdlib(mut self, stdlib: Stdlib) -> Self {
        // The `std` namespace is a Map of module-name -> content, replaced wholesale:
        // the stdlib is crate-controlled and has a single source.
        self.modules.retain(|path, _| !path.starts_with("std."));
        for StdlibModule(module) in &stdlib.modules {
            self.record(format!("std.{}", module.name), module);
        }
        let modules = stdlib
            .modules
            .into_iter()
            .map(|StdlibModule(module)| (MapKey::from(module.name), module.content))
            .collect::<ValueMap>();
        self.registry
            .insert("std".to_string(), Value::Map(modules.into()));
        self
    }

    /// Appends a dynamic import resolver.
    /// Resolvers are queried in registration order, and only for specifications
    /// the import registry does not claim.
    pub fn append_resolver(mut self, resolver: Arc<dyn ImportResolver>) -> Self {
        self.resolvers.push(resolver);
        self
    }

    /// Finalizes into a shared [`Importer`].
    pub fn build(self) -> Arc<Importer> {
        Arc::new(Importer {
            registry: Arc::new(self.registry),
            modules: self.modules.into_values().collect(),
            resolvers: Arc::from(self.resolvers),
        })
    }
}

impl Importer {
    /// Every module of the registry, in path order:
    /// each [`StdlibModule`] (`std.math`), [`Extension`] (`ext.uuid`), and [`HostComponent`].
    ///
    /// Modules an [`ImportResolver`] serves are not among them: they exist only once imported.
    pub fn modules(&self) -> &[RegisteredModule] {
        &self.modules
    }

    pub(crate) fn import(&self, target: &str, ctx: &ImportCtx) -> Result<Value, FrostError> {
        // `target` is a `.`-separated path. The first segment selects a top-level
        // registry entry; the rest descend through nested Maps. A top-level hit is
        // registry-exclusive and never reaches a resolver, so `std`/`ext` and any
        // host component own their whole subtree and cannot be shadowed.
        if target.is_empty() {
            return Err(FrostError::from_static(
                "import requires a non-empty module name",
            ));
        }

        let mut segments = target.split('.');
        let first = segments
            .next()
            .expect("split always yields a first segment");

        let Some(root) = self.registry.get(first) else {
            return self.resolve_dynamic(target, ctx);
        };

        // Bind through each remaining segment: descend into a Map, else fail. A miss
        // or a non-Map value along the way is a final error, never a resolver fallback.
        segments
            .try_fold((first, root), |(name, current), segment| match current {
                Value::Map(map) => {
                    let next = map.get_str(segment).ok_or_else(|| {
                        FrostError::from_string(format!("Could not resolve import '{target}'"))
                    })?;
                    Ok((segment, next))
                }
                _ => Err(FrostError::from_string(format!(
                    "Cannot import '{target}': '{name}' is not a module"
                ))),
            })
            .map(|(_, value)| value.clone())
    }

    /// Offer an unclaimed specification to each resolver in registration order.
    /// The first to claim it wins; a resolver's error ends the search.
    fn resolve_dynamic(&self, target: &str, ctx: &ImportCtx) -> Result<Value, FrostError> {
        for resolver in self.resolvers.iter() {
            if let Some(value) = resolver.resolve(ctx, target)? {
                return Ok(value);
            }
        }
        Err(FrostError::from_string(format!(
            "Could not resolve import '{target}'"
        )))
    }
}
