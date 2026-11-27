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
The host running the script receives that Map ([`lang.overview`]).
A script that imports this one receives the Map as the value of the import (see "File modules" below).

Exporting does not change the definition.
An exported name is an ordinary binding for the rest of the script:

```frost
export def base = 10
export defn add_base(n) -> n + base

add_base(5)
#= {result: 15}
```

The rules of [`lang.bindings`] and [`lang.functions`] apply to it unchanged.
For example, a name is still bound only once in a scope.

`export defn` exports a function, which may call itself by its name:

```frost
export defn fact(n) -> if n <= 1: 1 else: n * fact(n - 1)

fact(5)
#= {result: 120}
```

`export def` with a lambda as its value also exports a function.
Like any `def`, though, `export def` takes no parameters.
Write `export defn add(x, y) -> x + y`, not this:

```rejected-frost
export def add(x, y) -> x + y
```

### Where an export may appear

`export` goes at the top level of a script, followed on the same line by `def` or `defn`.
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

### What is exported

Only definitions written with `export` are exported.
A plain top-level `def` stays private to the script, even when an export is computed from it:

```frost illustrative
def hidden = 1
export def shown = hidden + 1    # exports `shown` only
```

An export whose value is `null` is still an export: the Map of exports has its key.
An exported name is exported even if the script never reads it,
and the compiler does not warn that it is unused (see [`lang.errors`]).

Export names are case-sensitive, so `total` and `Total` are two different exports.
A leading underscore has no special meaning.
`_` alone is a discard and exports nothing.

### Exporting a pattern

`export def` with a pattern exports every name the pattern binds, including names in nested patterns.
The pattern follows the rules of [`lang.patterns`], as in any `def`.
What each part exports:

| Part of the pattern | Exports |
|---|---|
| A name, alone or with a type constraint | that name |
| A shorthand Map entry, `{host}` | the key's name, `host` |
| An explicit Map entry, `{port: p}` | the name it binds, `p`, not the key |
| A rest binding, such as `...others` | the name after `...`, `others` |
| `as whole` | `whole` |
| An optional Map entry, `{k?}` or `{k?: p}` | each name under it, even when the key is absent |
| Alternatives, `{a} \| [a]` | each name once, bound by whichever alternative matched |
| A discard `_`, a literal, or a value pattern `(expr)` | nothing, since it binds no name |

This exports `host`, `p`, `first`, and `more`:

```frost
export def {host, port: p, tags: [first, ...more]} = {host: 'h', port: 80, tags: ['a']}

[host, p, first, more]
#= {result: ['h', 80, 'a', []]}
```

### When an export is computed

An exported value is computed once, when its definition runs, in order with the rest of the script.
Reading the name later does not run the definition again:

```frost
print('before')
export def printed = print('side effect')
print('after')
[printed, printed]
#= {result: [null, null], printed: ['before', 'side effect', 'after']}
```

As with any `def`, the script cannot read an export before its definition ([`lang.bindings`]).
This holds inside functions too.
A function written above an export cannot use it, even if the function is called only after the export is defined:
the name is not defined there, so the script does not compile.

An export may have the same name as a global.
The same rule applies: the name refers to the export only after its definition.
So in the export's own value, the name still refers to the global:

```frost
export def len = len([1, 2])
len
#= {result: 2}
```

### When an export raises

If computing an exported value raises an error, the script ends there, as with any runtime error (see [`lang.errors`]).
The definitions after it never run:

```frost
export def before = 1
export def failing = error('in the export')
export def after = print('never printed')
#= {raises: 'in the export', printed: []}
```

An exported pattern that does not match its value raises an error, as in any `def`:

```frost
export def [a, b] = [1]
#= {raises: 'exactly 2'}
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

If the module's Map has no entry for a name in the pattern, the `def` raises an error, as with a missing key in any Map pattern:

```frost
def {nope} = import('std.math')
nope
#= {raises: 'nope'}
```

`import` is an ordinary function.
A call to it may appear wherever an expression may, and the module name may be computed as the script runs:

```frost
def lib = 'math'
import($'std.${lib}').sqrt(16.0)
#= {result: 4.0}
```

`import` can be passed as a value, for example to [`global@try_call`],
which calls it and returns a Map whose `ok` says whether the call succeeded:

```frost
try_call(import, ['nope']).ok
#= {result: false}
```

Because `import` is a function, there is no import statement and no `from` form.
Statements like these, common in other languages, are rejected:

```rejected-frost
import std.math
from math import sqrt
```

Call `import` instead, and destructure its value to take single names:
`def math = import('std.math')`, or `def {sqrt} = import('std.math')`.

### Import errors

`import` raises an error when the host has no module of that name:

```frost
import('std.nope')
#= {raises: 'resolve'}
```

It also raises an error when its argument is an empty String or is not a String.
A module name may go down to a single value inside a module, such as the function in `import('std.math.sqrt')`, but no further:
`import('std.math.sqrt.x')` raises an error.
`import` takes exactly one argument; a call with none, or with more than one, raises an error.

The importing script may catch any of these errors with [`global@try_call`].
A file module can also fail as it is imported; see "File modules" below.

### What is importable

The host decides what is importable: which names lead to a module, and what each module is.
A host may make nothing importable at all, so that every import raises an error.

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

```frost
def std = import('std')
std.math.sqrt(4.0)
#= {result: 2.0}
```

Each module has its own page, such as [`std.math`].

### File modules

A file module is a script in a file.
A host serves file modules if it enables them, as the `frost` command does.
Any script can be a module; nothing marks it as one.

A module name refers to a file when it is a list of names separated by `.`.
Each name starts with an ASCII letter or underscore, followed by any number of ASCII letters, digits, and underscores.
Each name but the last is a directory, and the last name is a file, with the `.frst` extension added:
`lib.strings` refers to `lib/strings.frst`.
A module name of any other form, such as `my-module` or `./utils.frst`, refers to no file.

Importing a file module returns the Map of its exports.
The value of the module's last expression is not part of the result,
and importing a module without exports returns an empty Map.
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

`greet` uses `punctuation`, which the module does not export.
This works because an exported function captures the bindings it uses, as any lambda does (see [`lang.functions`]).
So a plain top-level `def` is how a module keeps a helper private.

A module has its own scope.
It sees the globals and its own bindings, but never the bindings of the script that imports it.
This holds even when that script shadows a global ([`lang.bindings`]).
If a module uses a name that only the importing script binds, that name is not defined in the module, and the module does not compile.

A module runs as an imported script, so [`global@imported`] returns `true` at its top level.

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
Two modules that import the same third module do not form a cycle.

A file module that fails to import raises an error at the import.
The most common causes are these (the list is not exhaustive; a host may fail an import for reasons of its own):

- the module does not compile;
- the module raises an error; the import raises that same error;
- the module calls [`global@fatal`]; the import raises an ordinary error instead, with the message given to `fatal`;
- the module's file cannot be read;
- the import closes an import cycle.

The importing script may catch any of these with [`global@try_call`]:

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
It takes no arguments.

```frost
imported()
#= {result: false}
```

A script can work both as a module and as a script run directly.
Code that should run only when the script is run directly goes under `if not imported():`.
Run directly, this script prints a greeting; imported, it only exports `greet`:

```frost
export defn greet(name) -> $'hello, ${name}'

if not imported(): print(greet('world'))
#= {result: null, printed: ['hello, world']}
```

Write the call, `imported()`, with parentheses.
The bare name `imported` is a function, and a function is truthy, so `if not imported:` never runs its branch.
