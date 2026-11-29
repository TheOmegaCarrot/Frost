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
It is rejected anywhere else: in a `do` block, a lambda's body, an `if` branch, or a `match` arm.
For example, this is rejected:

```rejected-frost
defn make() -> {
    export def y = 1
    y
}
```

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

Import statements in the style of other languages are rejected:

```rejected-frost
import std.math
from math import sqrt
```

Write `def math = import('std.math')` or `def {sqrt} = import('std.math')` instead.

### Import errors

`import` raises an error when the host has no module of that name:

```frost
import('std.nope')
#= {raises: 'resolve'}
```

A file module can also fail as it is imported; see "File modules" below.

### What is importable

The host decides what is importable: which names lead to a module, and what each module is.
A host may make nothing importable at all.

| Module name | Module |
|---|---|
| `std`, and names under it, such as `std.math` | the standard library, as far as the host provides it |
| `ext`, and names under it | the extensions the host installs |
| Other names the host reserves for its own modules | values the host provides |
| Any other name or dotted path of names, such as `util` or `lib.strings` | a file module, if the host serves them |

The host looks up the names it reserves, such as `std` and `ext` when it provides them, before any file.
So a file under a directory with such a name, such as `std/math.frst`, is never imported.

### Standard library and extension modules

`import` can load any level of the standard library or of an extension:
a whole namespace (`import('std')` returns a Map of its modules), a module (`import('std.encoding')`), a module within it (`import('std.encoding.b64')`), or a single value, such as a function:

```frost
def encode = import('std.encoding.b64.encode')
encode('hi')
#= {result: 'aGk='}
```

Only the last name may be such a value: `import('std.math.sqrt.x')` raises an error.

Each module has its own page, such as [`std.math`].

### File modules

A file module is a script in a file.
A host serves file modules if it enables them, as the `frost` command does.
Any script can be a module.

A module name refers to a file when it is a list of names separated by `.`.
Each name starts with an ASCII letter or underscore, followed by any number of ASCII letters, digits, and underscores.
Each name but the last is a directory, and the last name is a file, with the `.frst` extension added:
`lib.strings` refers to `lib/strings.frst`.
A module name of any other form, such as `my-module` or `./utils.frst`, refers to no file.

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
It sees the globals and its own bindings, never the bindings of the script that imports it.
So if that script shadows a global, the module still sees the global.

A host that serves file modules searches a list of module directories, in order.
The first directory that has the file serves it.
A module finds its own imports through those same directories, never relative to its own file.
For example, in `pkg/outer.frst`, `import('inner')` loads `inner.frst` from a module directory, not `pkg/inner.frst`.
To load `pkg/inner.frst`, write `import('pkg.inner')`, from any module.
Whether an import may follow a symbolic link is the host's choice.

A module name should use the same case as its file's path.
On a filesystem that ignores case, `Util` and `util` find the same file,
but whether they load as one module or as two separate modules depends on the platform.

How often a module runs is the host's choice.
The `frost` command runs each file module once, at its first import.
Every later import of the same file receives the same exports.
If importing a module raised an error, its next import runs it again.
Since a host may run a module more than once, a module's top level should do no more than define its exports.

A module that imports itself, directly or through other modules, forms an import cycle.
The import that closes the cycle raises an error.

A file module that fails to import raises an error at the import.
Common causes, besides an import cycle:

- the module does not compile;
- the module raises an error; the import raises that same error;
- the module calls [`global@fatal`]; the import raises an ordinary error instead, with the message given to `fatal`;
- the module's file cannot be read.

The importing script may catch any import error with [`global@try_call`]:

```frost illustrative
def loaded = try_call(import, ['plugin'])
if loaded.ok: loaded.value else: {}
```

### Modules under the `frost` command

The `frost` command makes these importable: the whole standard library, every first-party extension under `ext`, and file modules.
It searches these module directories, in order:

1. the directory of the script file it runs, when it runs one;
2. the working directory;
3. each directory listed in the environment variable `FROST_MODULE_PATH`, separated as in the platform's `PATH` (by `:` on Unix-like systems, `;` on Windows).

A directory that does not exist is skipped.

The `frost` command follows symbolic links.
A module reached through a link is the file the link leads to, so two links to one file are one module.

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
