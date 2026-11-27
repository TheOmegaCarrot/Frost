# Modules

A script shares values through its exports, and uses the values of other modules by importing them.
`export` marks a top-level definition as one the host, or a script importing this one, can get at.
The global [`global@import`] loads a module by name and gives its value,
and [`global@imported`] tells a script whether it was imported.

## Exports

`export` before a top-level `def` or `defn` makes the names it binds exports:

```frost illustrative
export def greeting = 'hello'                        # exports `greeting`
export defn greet(name) -> $'${greeting}, ${name}'   # exports `greet`
```

The exports form a Map from each exported name to its value.
The host running the script receives that Map ([`lang.overview`]).
A script importing this one as a file module receives the Map as the import's value.

Exporting does not change the definition.
An exported name is an ordinary binding for the rest of the script:

```frost
export def base = 10
export defn add_base(n) -> n + base
add_base(5)
#= {result: 15}
```

The rules of [`lang.bindings`] and [`lang.functions`] apply to it unchanged, binding a name once per scope included.

`export defn` exports a function, which may call itself by its name:

```frost
export defn fact(n) -> if n <= 1: 1 else: n * fact(n - 1)
fact(5)
#= {result: 120}
```

`export def` takes no parameters; a function is exported with `export defn`.
A `def` with parameters is rejected with "`def` takes no parameters", and the error suggests `export defn`:

```rejected-frost
export def add(x, y) -> x + y
```

### Where an export may appear

`export` is only allowed at the top level.
It is rejected in a `do` block, a lambda's body, an `if` branch, and a `match` arm,
each with the help "`export` is only allowed at the top level":

```rejected-frost
defn make() -> {
    export def y = 1
    y
}
```

`export` takes a definition: `def` or `defn` follows it.
Anything else is rejected with the help
"`export` takes a definition: `export def x = ...` or `export defn f(...) -> ...`".
That includes an expression, a lambda, a second `export`, and nothing at all, as when a line break follows `export` ([`lang.lexical`]):

```rejected-frost
export fn x -> x
```

### What is exported

Only definitions written `export` are exported.
A plain top-level `def` stays private to the script, even when an export is computed from it:

```frost illustrative
def hidden = 1
export def shown = hidden + 1    # exports `shown` only
```

Every name written `export` is exported, whatever its value and whether or not the script reads it.
An export bound to `null` is present among the exports, distinct from no export at all.
An exported name never draws the unused-binding warning (see [`lang.errors`]).

An export's name is exactly the name bound, so names differing only in case are distinct exports.
Only the lone `_` discards.

### Exporting a pattern

`export def` with a pattern exports every name the pattern binds, at every depth, each once.
The pattern follows the rules of [`lang.patterns`], as in any `def`.
What each part exports:

| Part of the pattern | Exports |
|---|---|
| A name, alone or with a type constraint | that name |
| A shorthand Map entry, `{host}` | the key's name, `host` |
| An explicit Map entry, `{port: p}` | the name it binds, `p`, not the key |
| A rest binding, `...rest` | `rest` |
| `as whole` | `whole` |
| An optional Map entry whose key is absent | each name under it |
| Alternatives, `{a} \| [a]` | each name once, bound by whichever alternative matched |
| A discard, a literal, or a value pattern | nothing, as it binds no name |

This exports `host`, `p`, `first`, and `rest`:

```frost
export def {host, port: p, tags: [first, ...rest]} = {host: 'h', port: 80, tags: ['a']}
[host, p, first, rest]
#= {result: ['h', 80, 'a', []]}
```

### When an export is computed

An exported value is computed once, when its definition runs, in order with the rest of the script.
Reading the name later repeats nothing:

```frost
print('before')
export def printed = print('side effect')
print('after')
[printed, printed]
#= {result: [null, null], printed: ['before', 'side effect', 'after']}
```

An export may take the name of a global.
The name means the export only after its definition, so the export's own value still reads the global:

```frost
export def len = len([1, 2])
len
#= {result: 2}
```

No part of the script may read an export before its definition,
not even a function defined earlier and called later (see [`lang.bindings`]).

### When an export raises

An error raised while computing an exported value ends the script there, as any runtime error does (see [`lang.errors`]).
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
#= {raises: 'expected an Array of exactly 2 elements'}
```

## Importing

[`global@import`], called as `import(spec)`, loads the module named by the String `spec`, its specification, and gives the module's value:

```frost
def math = import('std.math')
math.sqrt(16.0)
#= {result: 4.0}
```

`import` is a function, not a statement.
An import statement in the style of another language is rejected, with help showing the call,
"load a module by calling `import`: `def math = import('std.math')`":

```rejected-frost
import std.math
```

For a bare module name, as in `import math`, the help adds that Frost's own modules are under `std.`.
For a path, as in `import './utils.frst'`, the help is
"load a module by calling `import` with its dotted name, like `def math = import('std.math')`".

There is no `from` form.
`from math import sqrt` is rejected with "expected a line break or `;`, but found `math`", and no help:

```rejected-frost
from math import sqrt
```

A module's value is often a Map, which a Map pattern destructures (see [`lang.patterns`]):

```frost
def {sqrt, cbrt} = import('std.math')
[sqrt(16.0), cbrt(27.0)]
#= {result: [4.0, 3.0]}
```

A name the module's Map lacks raises an error, as a missing key does in any Map pattern of a `def`:

```frost
def {nope} = import('std.math')
nope
#= {raises: 'Map has no value at key "nope"'}
```

A call to `import` may appear wherever an expression may, and its specification may be computed as the script runs:

```frost
def name = 'math'
import($'std.${name}').sqrt(16.0)
#= {result: 4.0}
```

`import` is also passed as a value like any function, as to [`global@try_call`]:

```frost
try_call(import, ['nope']).error
#= {result: "Could not resolve import 'nope'"}
```

### Import errors

Each of these raises an error, which the importer may catch with [`global@try_call`]:

| Import | Error |
|---|---|
| A specification nothing importable has, as `import('nope')` | `Could not resolve import 'nope'` |
| An empty specification, `import('')` | `import requires a non-empty module name` |
| A specification that is not a String, as `import(1)` or `import(x'61')` | `Function import requires String as argument 1, got Int` (naming the type given) |
| A specification reaching past a function, as `import('std.math.sqrt.x')` | `Cannot import 'std.math.sqrt.x': 'sqrt' is not a module` |
| No specification, or more than one, as `import()` | `Function import expects 1 argument, but was called with 0` (giving the count) |

```frost
import(x'61')
#= {raises: 'requires String as argument 1, got Bytes'}
```

A file module that fails to import raises its own errors, given under "File modules" below.

### What a specification names

The host decides what is importable: which specifications name a module, and what each gives.
A host may make nothing importable at all, so that every import raises.

| Specification | Module |
|---|---|
| `std`, and names under it, as `std.math` | the standard library, as far as the host provides it |
| `ext`, and names under it | the extensions the host installs |
| Other names the host claims | values the host provides |
| Any other name or dotted path of names, as `util` or `lib.strings` | a file module, where the host serves them |

The names the host claims, such as `std` and `ext` when it provides them, are looked up before any file.
A file under a directory of such a name, such as `std/math.frst`, is never imported.

### Standard library and extension modules

`import` reaches into the standard library or an extension at any depth:
a whole namespace (`import('std')`, a Map of its modules), a module (`import('std.encoding')`), a module within it (`import('std.encoding.b64')`), or a single function:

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

Each module is documented on its own page, as [`std.math`] is.

### File modules

A file module is a script in a file, which a host serves when it enables file modules, as the `frost` command does.
Any script may be a module; nothing marks it as one.

A module has its own scope: it sees the globals and its own bindings, never those of the script importing it,
not even one shadowing a global ([`lang.bindings`]).
A name that only the importer binds is not defined in the module, so the module does not compile.

A specification names a file when it is a `.`-separated path of names,
each an ASCII letter or underscore followed by ASCII letters, digits, and underscores.
Each name but the last is a directory, and the last names a file with the `.frst` extension added:
`lib.strings` names `lib/strings.frst`.
A specification of any other shape, such as `my-module` or `./utils.frst`, names no file.

A specification should match the case of its file's path.
On a filesystem that ignores case, `Util` and `util` find the same file,
and whether they are one module or two, each run with its own exports, depends on the platform.

The host searches its module directories in order, and the first that has the file serves it.
A module finds its own imports through those same directories, never relative to its own file.
In `pkg/outer.frst`, `import('inner')` is the `inner.frst` of a module directory, not `pkg/inner.frst`;
that file is `import('pkg.inner')` everywhere.
Whether an import may pass through a symbolic link is the host's choice.

Importing a file module gives the Map of its exports.
The module's own value is not part of it, and a module without exports gives an empty Map.
A module `greet.frst`:

```frost illustrative
def punctuation = '!'
export def greeting = 'hello'
export defn greet(name) -> $'${greeting}, ${name}${punctuation}'
'the value of greet.frst'
```

A script importing it:

```frost illustrative
def greeter = import('greet')
keys(greeter)                         # ['greet', 'greeting']
def {greet} = greeter
greet('world')                        # 'hello, world!'
```

`greet` uses `punctuation`, which the module does not export:
an exported function captures the bindings it uses, as any lambda does (see [`lang.functions`]).
A plain top-level `def` is how a module keeps a helper private.

A module runs as an imported script, so [`global@imported`] gives `true` at its top level.

How often a module runs is the host's choice.
The `frost` command runs each file module once, at its first import,
and every later import of the same file receives the same exports.
A module whose import raised is run again by its next import.
A host may run a module more than once, so a module's top level should do no more than define its exports.

A module that imports itself, however indirectly, is an import cycle.
The import that closes the cycle raises an error naming the modules in it, in order.
Two modules importing a third is no cycle.

A file module that fails to import raises an error at the import:

| Failure | Error at the import |
|---|---|
| The module does not compile | `Cannot import 'bad': '...' does not compile:`, followed by the diagnostics |
| The module raises an error | that same error, carrying the value the module raised |
| The module calls [`global@fatal`] | an ordinary error with the message `fatal` was given |
| The file cannot be read | `Cannot import 'bad': cannot read '...'`, followed by the reason |
| An import cycle | `Import cycle: a -> b -> a` |

The importer may catch any of these with [`global@try_call`]:

```frost illustrative
def loaded = try_call(import, ['plugin'])
if loaded.ok: loaded.value else: {}
```

### Modules under the `frost` command

The `frost` command makes importable the whole standard library, every first-party extension under `ext`, and file modules.
It searches these module directories, in order:

1. the directory of the script file it runs, when it runs one;
2. the working directory;
3. each directory listed in the environment variable `FROST_MODULE_PATH`, separated as in the platform's `PATH` (by `:` on Unix-like systems, `;` on Windows).

Any of these directories that does not exist is skipped.

The `frost` command follows symbolic links.
A module reached through a link is the file the link leads to, so two links to one file are one module.

## Whether a script was imported

[`global@imported`], called as `imported()`, gives `true` when the running script was imported by another, and `false` when the host ran it directly.
It takes no arguments.

```frost
imported()
#= {result: false}
```

A script can serve both as a module and as a script run directly.
Code that should run only when the script is run directly goes under `if not imported():`.
Run directly, this script greets; imported, it only exports `greet`:

```frost
export defn greet(name) -> $'hello, ${name}'
if not imported(): print(greet('world'))
#= {result: null, printed: ['hello, world']}
```
