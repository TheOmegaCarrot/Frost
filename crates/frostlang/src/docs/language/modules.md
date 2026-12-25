# Modules

A script shares values by exporting them, and uses values from other modules by importing them.
`export` marks a top-level definition so that the host, or a script that imports this one, can read its value.
The global function [`global@import`] loads a module by name and returns its value,
and [`global@imported`] tells a script whether it was imported.

## Exports

`export` before a top-level `def` or `defn` makes the names it binds exports:

```frost illustrative
export def greeting = 'hello'                        # exports `greeting`
export defn greet(name) -> $'${greeting}, ${name}'   # exports `greet`
```

The exports form a Map from each exported name to its value.
The host running the script receives that Map ([`lang.overview`]),
and so does a script that imports this one (see "File modules" below).
An export whose value is `null` is still in the Map.

In its own script, an exported name is an ordinary binding,
and the rules of [`lang.bindings`] and [`lang.functions`] apply to it unchanged:

```frost
export def base = 10
export defn add_base(n) -> n + base

add_base(5)
#= {result: 15}
```

### Where an export may appear

`export` goes at the top level of a script, followed by `def` or `defn`.
To export a value computed inside a function, call the function at the top level and export its result:
`export def y = make()`.

### Exporting a pattern

`export def` with a pattern exports every name the pattern binds, including names in nested patterns.
An explicit Map entry such as `{port: p}` exports the name it binds, `p`, not the key.
A name under an optional Map key, such as `{k?}`, is exported even when the key is absent.

This exports `host`, `p`, `first`, and `more`:

```frost
export def {host, port: p, tags: [first, ...more]} = {host: 'h', port: 80, tags: ['a']}

[host, p, first, more]
#= {result: ['h', 80, 'a', []]}
```

## Importing

[`global@import`], called as `import(name)`, loads a module and returns the module's value.
Its argument is the module's name as a String, such as `'std.math'`:

```frost
def math = import('std.math')
math.sqrt(16.0)
#= {result: 4.0}
```

A module's value is often a Map.
A Map pattern destructures it, binding its entries by name (see [`lang.patterns`]):

```frost
def {sqrt, cbrt} = import('std.math')
[sqrt(16.0), cbrt(27.0)]
#= {result: [4.0, 3.0]}
```

`import` is an ordinary function.
A call to it may appear wherever an expression may, and the module name may be computed as the script runs:

```frost
def lib = 'math'
import($'std.${lib}').sqrt(16.0)
#= {result: 4.0}
```

### Import errors

`import` raises an error when the host has no module of that name:

```frost
import('std.nope')
#= {raises: 'resolve'}
```

The importing script may catch any import error with [`global@try_call`]:

```frost
def loaded = try_call(import, ['plugin'])
if loaded.ok: loaded.value else: {}
#= {result: {}}
```

### What is importable

The host decides what is importable: which names lead to a module, and what each module is.
A host may make nothing importable at all.

| Module name | Module |
|---|---|
| `std`, and names under it, such as `std.math` | the standard library, as far as the host provides it |
| `ext`, and names under it | the library extensions the host installs |
| Any other name | whatever the host defines; the host documents it |

When a host provides `std` or `ext`, every name under it refers to the standard library or an extension,
never to anything else the host serves.

### Standard library and extension modules

`import` can load any level of the standard library or of an extension:
a whole namespace (`import('std')` returns a Map of its modules), a module (`import('std.encoding')`), a module within it (`import('std.encoding.b64')`), or a single value, such as a function:

```frost
def encode = import('std.encoding.b64.encode')
encode('hi')
#= {result: 'aGk='}
```

A value that is not a module can only come last in the name:
`import('std.math.sqrt.x')` raises an error, because `sqrt` is a function.

Each module has its own page, such as [`std.math`].

### File modules

A file module is a script in a file; any script can be one.
Some hosts serve file modules, as the `frost` command does.
Each such host documents which names lead to which files.

Importing a file module returns the Map of its exports.
The value of the module's last expression is not part of the result.
For example, here is a module `greet.frst`:

```frost illustrative
def punctuation = '!'
export def greeting = 'hello'
export defn greet(name) -> $'${greeting}, ${name}${punctuation}'

'the value of greet.frst'
```

And a script that imports it:

```frost illustrative
def greeter = import('greet')
greeter @ keys()                      # ['greet', 'greeting']

def {greet} = greeter
greet('world')                        # 'hello, world!'
```

`greet` still uses `punctuation`, though the module does not export it:
a top-level `def` without `export` keeps a helper private to its module.

A module has its own scope.
It sees the [globals](frost:lang.globals) and its own bindings, never the bindings of the script that imports it.
Names the host pre-binds for the script it runs are not visible to the modules it imports ([`lang.overview`]).

How often a module runs is the host's choice.
Since a host may run a module more than once, a module's top level should only make definitions:
its exports and the helpers they use.

A module that imports itself, directly or through other modules, forms an import cycle,
and importing it raises an error.

A file module that fails to import raises an error at the import.
Common causes, besides an import cycle:

- the module does not compile;
- the module raises an error; the import raises that same error;
- the module calls [`global@fatal`]; the import raises an ordinary error instead, with the message given to `fatal`.

## Whether a script was imported

[`global@imported`], called as `imported()`, returns `true` when another script imported the running script.
It returns `false` when the host ran the script directly.
So code under `if not imported():` runs only when the script is run directly.
Run directly, this script prints a greeting; imported, it only exports `greet`:

```frost
export defn greet(name) -> $'hello, ${name}'

if not imported(): print(greet('world'))
#= {result: null, printed: ['hello, world']}
```

Write the parentheses: the bare name `imported` is a function, which is truthy, so `if not imported:` never runs its branch.
