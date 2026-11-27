# Overview

What a Frost script is and how it runs: its statements, its value and exports, immutable values, the globals, and the host that runs it.

Frost is a dynamically typed functional language, made to be embedded in a host application.
This reference describes the language completely and exactly, one topic per page.
It is not the place to start learning Frost; for that, see the [introduction](frost:intro.welcome).

## Scripts

A script is a sequence of statements, each run once, in order.
Statements are separated by line breaks or `;` (see [`lang.lexical`]).

A statement is either a definition or an expression:

| Statement | Form | See |
|---|---|---|
| Definition | `def pattern = value` | [`lang.bindings`] |
| Function definition | `defn name(parameters) -> body` | [`lang.functions`] |
| Export | `export def ...` or `export defn ...` | [`lang.modules`] |
| Expression statement | any expression | [`lang.expressions`] |

Everything that is not a definition is an expression.
Every expression has a value.
A definition has no value, so it cannot stand where an expression is expected, even in parentheses.
Writing one there is a compile error, "expected an expression, but found `def`" (or `defn`).
Its help names the fix; here, it reads "a definition is a statement; for statements inside an expression, use a block: `do { ... }`":

```rejected-frost
def y = (def x = 1)
```

A [`do` expression](frost:lang.expressions) and a lambda's block body (see [`lang.functions`]) hold statements in the same way.

[`lang.errors`] describes warnings, and compile errors, which reject a script before any of it runs.

## The script's value

The script's value is the value of its last statement, when that statement is an expression.
It is also called the script's *tail*.
The values of earlier statements are discarded:

```frost
'first'
[2]
'third'
#= {result: 'third'}
```

A statement whose value is discarded still runs, with all its effects:

```frost
print('one')
[print('two'), print('three')]
'end'
#= {result: 'end', printed: ['one', 'two', 'three']}
```

An error it raises still ends the script (see [`lang.errors`]).

The script's value may be of any type, a Function included.

A script whose last statement is a definition, whether a `def`, a destructuring `def`, or a `defn`, has the value `null`, whatever the definition binds:

```frost
def answer = 42
#= {result: null}
```

Only the last statement counts.
An expression followed by a definition is not the script's value:

```frost
def answer = 42
answer
def unused = 1
#= {result: null}
```

A script with no statements has the value `null`.
This holds for an empty script, a script of only comments and blank lines, and a script of only `;`:

```frost
# Nothing but a comment.
#= {result: null}
```

Empty statements, from doubled or trailing `;`, and comments after the last statement do not change the script's value:

```frost
;1;;2; # the value is 2
#= {result: 2}
```

## Exports

A script's top-level definitions marked `export` are its exports: the bindings a host, or a script importing it, receives.

Exports sit alongside the script's value.
An export is not the script's value, even as the last statement:

```frost
export def answer = 42
#= {result: null}
```

A script that runs to its end has two results: its value and its exports.
A script that raises an error ends there: its result is the error, with no value and no exports.
[`lang.modules`] describes exports in full, and how a script imports another.

## Immutability

A value never changes.
No operation changes a value in place: each builds a new value, and the value it started from is unchanged.
Here `xs + [3]` builds a new Array, and `xs` is still `[1, 2]`:

```frost
def xs = [1, 2]
def ys = xs + [3]
[xs, ys]
#= {result: [[1, 2], [1, 2, 3]]}
```

A binding is never reassigned either.
Reassigning a name is rejected (see [`lang.bindings`]), and so is assigning to an element or an entry (see [`lang.types`]).

One global holds hidden state that may change: [`global@mutable_cell`] makes a cell whose contents a script may replace.
The values a cell holds are themselves immutable.

[`lang.bindings`] covers defining a name again, and shadowing.
[`lang.types`] covers what immutability means for values that share parts.

## Side effects

Frost is functional, but not pure: a function may have effects, such as printing, or reading or writing files.
[`global@print`] prints (see [`lang.errors`]).
Standard library modules such as [`std.fs`] and [`std.os`] reach files, the environment, and the clock.
A host may offer modules of its own (see [`lang.modules`]).
An effect happens when evaluation reaches it, in the order [`lang.expressions`] describes.

## No loops

Frost has no loop statements: no `for`, `while`, or `until`, and no comprehensions.
Writing one is a compile error, whose help names the habit, as in "Frost has no `for` loop":

```rejected-frost
for x in [1, 2, 3]: print(x)
```

Functions do the iterating instead.
The globals [`global@map`], [`global@filter`], [`global@reduce`], and [`global@each`] take a collection and a function to apply:

```frost
[1, 2, 3] @ map(fn x -> x * 2) @ filter(fn x -> x > 2)
#= {result: [4, 6]}
```

Anything else repeats by recursion (see [`lang.functions`]):

```frost
defn countdown(n) -> if n == 0: [] else: [n] + countdown(n - 1)
countdown(3)
#= {result: [3, 2, 1]}
```

## The globals

The globals are the names every script has in scope without importing, such as [`global@len`], [`global@type`], and [`global@print`]:

```frost
[len('frost'), type(1.5)]
#= {result: [5, 'Float']}
```

Every global is a Function.
The set of globals is the same in every script: a host does not add to it.
Beyond the globals, the names in scope in a script are its own bindings and any its host pre-binds (see below).
Further values come from the modules a script imports with [`global@import`] (see [`lang.modules`]).

A global's name is an ordinary name, not a keyword: a script may bind it, shadowing the global (see [`lang.bindings`]).

Frost values have no methods.
`xs.map(f)` is [field access](frost:lang.expressions) on `xs`, reading an entry named `map`, not a call of the global [`global@map`]:

```frost
def xs = [1, 2]
xs.map(fn x -> x * 2)
#= {raises: 'Cannot index value of type Array'}
```

A global takes the value it works on as an argument, usually the first: `map(xs, f)`, or with the threading operator, `xs @ map(f)` (see [`lang.expressions`]).

## How a host runs a script

A host is the application running a script; the `frost` command is one host.
A host compiles a script, runs it, and receives its value and its exports, or the error that ended it.
It may call any function among them afterward, with arguments of its choosing.

A script is short-lived: it does its work and finishes.
Anything that waits or repeats, such as handling a stream of events, belongs to the host, which may run a script for each event, or call a function the script exports.

A host may pre-bind values: names in scope throughout the script, as though bound just outside it.
The script reads them like any binding, and may shadow them.

The `frost` command pre-binds one name, `args`, for the script it runs, unless run with `--no-args`: an Array of Strings, the script as the command line named it, then the arguments after it.
For `frost greet.frst Ada`, `args` is `['greet.frst', 'Ada']`:

```frost illustrative
# greet.frst
print($'hello, ${args[1]}')
```

`args` belongs to the script `frost` runs, not to the modules it imports.
An embedded script has no `args` unless its host binds one: naming `args` there is the compile error "`args` is not defined".
The `frost` command discards the script's value, so a script it runs shows its results by printing them.

A script can tell whether it is run directly or imported by another script with [`global@imported`] (see [`lang.modules`]).
