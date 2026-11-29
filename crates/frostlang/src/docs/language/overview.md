# Overview

What a Frost script is and how it runs: its statements, its value and exports, immutable values, repetition without loops, the globals, and the host that runs it.

Frost is a dynamically typed functional language, made to be embedded in a host application.
A *host* is the program that runs a script and uses its results; the last section of this page describes how.
This reference describes the whole language in detail, one topic per page.
It is not the place to start learning Frost; for that, read the [introduction](frost:intro.welcome).

## Scripts

A script is a sequence of statements, separated by line breaks or `;` (see [`lang.lexical`]).
A statement is either a definition or an expression.
The first three forms below are definitions:

| Statement | Form | See |
|---|---|---|
| Definition | `def pattern = value` | [`lang.bindings`] |
| Function definition | `defn name(parameters) -> body` | [`lang.functions`] |
| Exported definition | `export def ...` or `export defn ...` | [`lang.modules`] |
| Expression | any expression | [`lang.expressions`] |

Every expression has a value.
A definition has no value, so it cannot appear where an expression is expected.
To use statements inside an expression, write a [`do` expression](frost:lang.expressions):

```frost
def total = do {
    def x = 20
    x * 2 + 2
}
total
#= {result: 42}
```

A lambda's block body holds statements in the same way (see [`lang.functions`]).

A compile error rejects a script before any of it runs.
[`lang.errors`] describes compile errors and warnings.

## The script's value

The script's value is the value of its last statement, when that statement is an expression.
The values of earlier statements are discarded:

```frost
'first'
[2]
'third'
#= {result: 'third'}
```

The script's value may be any value, including a Function, which the host can then call.

If the last statement is a definition, the script's value is `null`, even when an expression comes just before it:

```frost
def answer = 42
answer
def unused = 1
#= {result: null}
```

A script with no statements, such as one of only comments, has the value `null`.

## Exports

A definition at the top level of a script may be marked `export`.
The names it binds are the script's exports.
A host that runs the script, or another script that imports it, receives them.
Exports are separate from the script's value: an `export def` as the last statement still leaves the value `null`.

A script that runs to its end has two results: its value and its exports.
A script that raises an error stops there, and its only result is the error.
[`lang.modules`] describes exports in full, and how one script imports another.

## Immutability

Values in Frost never change.
An operation that builds on a value makes a new value, and the original stays as it was.
Here `xs + [3]` builds a new Array, and `xs` is still `[1, 2]`:

```frost
def xs = [1, 2]
def ys = xs + [3]
[xs, ys]
#= {result: [[1, 2], [1, 2, 3]]}
```

Bindings never change either.
Frost has no assignment: once a name is bound, it keeps its value.
To work with an updated value, bind it to a new name with `def`.
An inner scope may bind the same name again; the new binding shadows the outer one and does not change it (see [`lang.bindings`]).

A function may still change state as a side effect, and that state may be shared with other functions.
The Function itself never changes, but calling it again may give a different result.
For example, [`global@mutable_cell`] makes a cell: a Map of Functions that read and replace the one value it holds.
The Map, and every value the cell holds, are still immutable:

```frost
def cell = mutable_cell(1)
def before = cell.get()
cell.exchange(2)
[before, cell.get()]
#= {result: [1, 2]}
```

[`lang.types`] covers what immutability means for a value held in several places, and how to build updated copies of Arrays and Maps.

## Side effects

Frost is functional, but not pure.
A function may have side effects, such as printing a line with [`global@print`], or reading and writing files.
Standard library modules such as [`std.fs`] and [`std.os`] give access to files, environment variables, and the clock.
A host may also provide modules of its own (see [`lang.modules`]).
An effect happens when evaluation reaches it, in the order [`lang.expressions`] describes.

## Repetition without loops

Frost repeats work with functions, not with loop statements.
The globals [`global@map`], [`global@filter`], [`global@reduce`], and [`global@each`] take a collection and a function, and apply the function across the collection's elements.
In the example below, the threading operator `@` passes the value on its left as the first argument of the call on its right, so `xs @ map(f)` is `map(xs, f)` (see [`lang.expressions`]).
`$($ * 2)` is an abbreviated lambda, a short way to write `fn x -> x * 2` (see [`lang.functions`]):

```frost
[1, 2, 3] @ map($($ * 2)) @ filter($($ > 2))
#= {result: [4, 6]}
```

Any other repetition uses recursion (see [`lang.functions`]):

```frost
defn countdown(n) -> if n == 0: [] else: [n] + countdown(n - 1)

countdown(3)
#= {result: [3, 2, 1]}
```

## The globals

The globals are functions that every script can use without importing them, such as [`global@len`], [`global@type`], and [`global@print`].
The set of globals is the same in every script; a host cannot add to it.
Besides the globals, a script can use its own bindings and any names its host pre-binds (see below).
More values come from the modules a script imports with [`global@import`] (see [`lang.modules`]).

A global's name is an ordinary name, not a keyword, so a script may shadow it (see [`lang.bindings`]).

A global usually takes the value it works on as its first argument, which is where `@` puts it, so `xs @ map(f)` stands in for a method call.

## How a host runs a script

A host compiles a script, runs it, and receives its results or the error that ended it.
Afterward, it may call any Function found in the script's value or exports, with arguments of its choosing.

A script is short-lived: it does its work and finishes.
Work that waits or repeats, such as handling a stream of events, belongs to the host.
The host may run a script for each event, or call a function that the script exports.

A host may also pre-bind names: it binds them to values before the script runs, as if in a scope around the script.
The script reads them like any other binding, and may shadow them.

The `frost` command is one host.
It does not show the script's value, so a script run with it prints what it needs to show.
By default, it pre-binds one name, `args`.
`args` is an Array of Strings: first the script's name exactly as written on the command line, then the arguments after it.
For `frost greet.frst Ada`, `args` is `['greet.frst', 'Ada']`, so this script prints `hello, Ada`:

```frost illustrative
# greet.frst
print($'hello, ${args[1]}')
```

`args` belongs only to the script that `frost` runs, not to the modules it imports.
A script run by another host has no `args` unless that host binds it.

[`global@imported`] tells a script whether it was run directly or imported by another script (see [`lang.modules`]).
