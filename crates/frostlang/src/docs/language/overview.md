# Overview

What a Frost script is and how it runs: its statements, its value and exports, immutable values, repetition without loops, the globals, and the host that runs it.

Frost is a dynamically typed functional language, made to be embedded in a host application.
A *host* is the program that runs a script and uses its results; the last section of this page describes how.
This reference describes the whole language in detail, one topic per page.
It is not the place to start learning Frost; for that, read the [introduction](frost:intro.welcome).

## Scripts

A script is a sequence of statements.
Each statement runs once, in order.
Statements are separated by line breaks or `;` (see [`lang.lexical`]).

A statement is either a definition or an expression.
The first three forms below are definitions:

| Statement | Form | See |
|---|---|---|
| Definition | `def pattern = value` | [`lang.bindings`] |
| Function definition | `defn name(parameters) -> body` | [`lang.functions`] |
| Exported definition | `export def ...` or `export defn ...` | [`lang.modules`] |
| Expression | any expression | [`lang.expressions`] |

Every expression has a value.
A definition has no value.
For this reason, a definition cannot appear where an expression is expected, even inside parentheses.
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

A statement whose value is discarded still runs, with all its effects:

```frost
print('one')
[print('two'), print('three')]
'end'
#= {result: 'end', printed: ['one', 'two', 'three']}
```

If such a statement raises an error, the error still ends the script (see [`lang.errors`]).

The script's value may be any value, including a Function, which the host can then call (see the last section of this page).

If the last statement is a definition, the script's value is `null`:

```frost
def answer = 42
#= {result: null}
```

This holds for every kind of definition, including a `def` that takes a value apart with a pattern ([`lang.patterns`]).

Only the last statement counts.
An earlier expression does not become the script's value, even when only a definition follows it:

```frost
def answer = 42
answer
def unused = 1
#= {result: null}
```

A script with no statements, such as an empty script or one of only comments, blank lines, and `;`, has the value `null`.
Empty statements (from doubled or trailing `;`) and comments after the last statement do not change the script's value.

## Exports

A definition at the top level of a script may be marked `export`.
The names it binds are the script's exports.
A host that runs the script, or another script that imports it, receives them.

Exports are separate from the script's value.
An export does not become the script's value, even as the last statement:

```frost
export def answer = 42
#= {result: null}
```

A script that runs to its end has two results: its value and its exports.
A script that raises an error stops there.
Its result is the error, with no value and no exports.
[`lang.modules`] describes exports in full, and how one script imports another.

## Immutability

Values in Frost never change.
No operation changes a value in place.
Each operation builds a new value instead, and the original value stays as it was.
Here `xs + [3]` builds a new Array, and `xs` is still `[1, 2]`:

```frost
def xs = [1, 2]
def ys = xs + [3]
[xs, ys]
#= {result: [[1, 2], [1, 2, 3]]}
```

Bindings never change either.
Frost has no assignment: once a name is bound, it keeps its value.
An element of an Array or an entry of a Map cannot be assigned either (see [`lang.types`]).
To work with an updated value, bind it to a new name with `def`.
An inner scope may also bind the same name again.
The new binding shadows the outer one; it does not change it (see [`lang.bindings`]).

One global provides state that can change.
[`global@mutable_cell`] makes a cell: a container whose contents a script can replace with another value.
The values the cell holds are still immutable; only which value it holds can change.

[`lang.types`] covers what immutability means for values that share parts.

## Side effects

Frost is functional, but not pure.
A function may have side effects, such as printing, or reading and writing files.
[`global@print`] prints a value; the Printing section of [`lang.errors`] describes it.
Standard library modules such as [`std.fs`] and [`std.os`] give access to files, environment variables, and the clock.
A host may also provide modules of its own (see [`lang.modules`]).
An effect happens when evaluation reaches it, in the order [`lang.expressions`] describes.

## Repetition without loops

Frost repeats work with functions, not with loop statements.
The globals [`global@map`], [`global@filter`], [`global@reduce`], and [`global@each`] take a collection and a function, and apply the function across the collection's elements.
In the example below, `@` passes the value on its left as the first argument of the call on its right, so `xs @ map(f)` is `map(xs, f)` (see [`lang.expressions`]).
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

Frost has no loop statements: there is no `for`, `while`, or `until`, and there are no comprehensions.
A loop written out of habit from another language is rejected:

```rejected-frost
for x in [1, 2, 3]: print(x)
```

Write `[1, 2, 3] @ each(print)` instead, or use another of the functions above.

## The globals

The globals are functions that every script can use without importing them, such as [`global@len`], [`global@type`], and [`global@print`]:

```frost
print(type(1.5))
len('frost')
#= {result: 5, printed: ['Float']}
```

The set of globals is the same in every script; a host cannot add to it.
Besides the globals, a script can use its own bindings and any names its host pre-binds (see below).
More values come from the modules a script imports with [`global@import`] (see [`lang.modules`]).

A global's name is an ordinary name, not a keyword.
A script may bind the same name, which shadows the global (see [`lang.bindings`]).

Frost values have no methods.
To apply a global to a value, pass the value as an argument: write `map(xs, f)`.
The threading operator `@` does the same and reads like a method call: `xs @ map(f)` is `map(xs, f)`.
A global usually takes the value it works on as its first argument, which is where `@` puts it.

`xs.map(f)` is [field access](frost:lang.expressions) followed by a call: it reads the entry named `map` from `xs`, and calls that entry with `f`.
It does not call the global [`global@map`].
Field access on a Map with no `map` entry raises an error.
So does field access on an Array:

```frost
def xs = [1, 2]
xs.map($($ * 2))
#= {raises: 'Cannot index'}
```

## How a host runs a script

A host compiles a script and runs it.
It then receives the script's value and its exports, or the error that ended the script.
Afterward, it may call any Function found in the script's value or exports, with arguments of its choosing.

A script is short-lived: it does its work and finishes.
Work that waits or repeats, such as handling a stream of events, belongs to the host.
The host may run a script for each event, or call a function that the script exports.

A host may also pre-bind values.
These are names the script can use anywhere, as if they were bound in a scope around the script.
The script reads them like any other binding, and may shadow them.

The `frost` command is one host.
It does not show the script's value, so a script run with it prints what it needs to show.
It pre-binds one name, `args`, unless it is run with `--no-args`.
`args` is an Array of Strings: first the script's name exactly as written on the command line, then the arguments after it.
For `frost greet.frst Ada`, `args` is `['greet.frst', 'Ada']`, so this script prints `hello, Ada`:

```frost illustrative
# greet.frst
print($'hello, ${args[1]}')
```

`args` belongs only to the script that `frost` runs, not to the modules it imports.
In an embedded script, `args` is not defined unless the host binds it.

A script can tell whether it is run directly or imported by another script with [`global@imported`] (see [`lang.modules`]).
