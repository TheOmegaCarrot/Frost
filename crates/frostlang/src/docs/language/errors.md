# Errors

What happens when a script goes wrong: runtime errors and their messages, raising and catching them, ending a run with `fatal`, compile errors and warnings, and printing.

## Runtime errors

A runtime error is raised while a script runs.
It carries a value, its payload: the message the language gives it, or any value raised with [`global@error`].
An error that nothing catches stops the script.
Nothing after it runs, so the first error raised is the one the host receives, in place of the script's value:

```frost
error('first')
error('second')
#= {raises: 'first'}
```

Effects before the error, such as printed text, still happen:

```frost
print('before')
1 / 0
print('after')
#= {raises: 'division by zero', printed: ['before']}
```

An error propagates out through every function call it was raised within, tail calls ([`lang.functions`]) and threaded calls ([`lang.expressions`]) included, until something catches it or it stops the script.
It propagates the same way out of a global that called back into a script's function, such as [`global@map`] or [`global@reduce`]:

```frost
defn check(n) -> if n < 0: error('negative') else: n
defn total(xs) -> reduce(xs, 0, fn acc, x -> acc + check(x))
total([1, -2, 3])
#= {raises: 'negative'}
```

Only code that runs raises.
A branch that is not taken, an operand that `and` or `or` skips, and a function that is never called raise nothing:

```frost
defn never_called() -> error('never')
[if false: error('if') else: 'safe', false and error('and'), true or error('or')]
#= {result: ['safe', false, true]}
```

Code whose value is unused still runs, and still raises.
This holds for a discarded expression statement ([`lang.overview`]) and an unread `def` ([`lang.bindings`]):

```frost
1 / 0
'unreached'
#= {raises: 'division by zero'}
```

When several parts of one expression would raise, the first in evaluation order raises ([`lang.expressions`] gives the order).

### What raises

The language raises a runtime error for each cause below.
Each row gives an example of the message and the page whose rules the cause breaks.

| Cause | Example message | Rules |
|---|---|---|
| An operator given a type it does not accept | `Cannot add incompatible types: Int + String` | [`lang.operators`] |
| Division or modulus by zero | `Division by zero`, `Modulus by zero` | [`lang.operators`] |
| Ordering values that have no order | `Cannot compare incompatible types: Int and String`, `Type Map is not orderable` | [`lang.operators`] |
| Int overflow | `Int overflow: 9223372036854775807 + 1` | [`lang.types.numbers`] |
| Calling a value that is not a function | `Attempt to call non-function value of type Int` | [`lang.expressions`] |
| Calling a function with the wrong number of arguments | `Function f expects 1 argument, but was called with 2` | [`lang.functions`] |
| A global given an argument of a type it does not accept | `Function len requires String or Bytes or Array or Map as argument 1, got Int` | the global's entry |
| Field access to a key the Map lacks | `Map has no value at key "x"` | [`lang.expressions`] |
| Field access to a value that is not a Map | `Cannot index value of type Int` | [`lang.expressions`] |
| Indexing with a key of the wrong type | `Cannot index Array with value of type Float` | [`lang.types.collections`] |
| A Map key of a type no key may have | `Type Array is not a valid Map key` | [`lang.types.collections`] |
| A `def` whose value does not match its pattern | `Pattern does not match: expected an Array of exactly 1 element` | [`lang.patterns`] |
| A `match` with no matching arm | `No match arm matches the value: 5` | [`lang.expressions`] |
| [`global@error`] | the payload | this page |
| [`global@assert`] given a falsy condition | `Failed assertion` | this page |

### Errors from patterns and arms

A `def` whose value does not match its pattern raises.
A `match` tries its next arm when an arm does not match, and raises when no arm matches ([`lang.expressions`]).
[`lang.patterns`] gives the patterns themselves.

An error raised while matching is an error, not a mismatch.
When computing a key, a value pattern, or a guard raises, the error propagates, and no other arm or alternative is tried:

```frost
match 1 {
    _ if: error('the guard raised') => 'first',
    _ => 'fallback',
}
#= {raises: 'the guard raised'}
```

### Messages

A message names the types involved, and the value or key where it helps.

A message about a function names the function.
A `defn` or a named lambda ([`lang.functions`]) is named by its function name.
Any other lambda that is the whole value of a `def` binding one name is named by that name.
Any other lambda is named `<lambda>`:

```frost
defn halve(n) -> n / 2
def double = fn n -> n * 2
[try_call(halve, []).error, try_call(double, []).error, try_call(fn n -> n, []).error]
#= {
#=     result: [
#=         'Function halve expects 1 argument, but was called with 0',
#=         'Function double expects 1 argument, but was called with 0',
#=         'Function <lambda> expects 1 argument, but was called with 0',
#=     ],
#= }
```

For a function with a rest parameter ([`lang.functions`]), the message reads `Function <lambda> expects at least 1 argument, but was called with 0`.
A global that takes a range of argument counts expects between the two: `Function assert expects between 1 and 2 arguments, but was called with 0`.

A type error from a global names the argument by its position, counting from 1.
In a threaded call, the threaded value is argument 1 ([`lang.expressions`]):

```frost
5 @ len()
#= {raises: 'Function len requires String or Bytes or Array or Map as argument 1, got Int'}
```

The message for a missing key, whether read by field access or required by a Map pattern in a `def`, suggests a present key close to it, if there is one:

```frost
def person = {name: 'Ada'}
person.nmae
#= {raises: 'Map has no value at key "nmae"; did you mean "name"?'}
```

A `def` whose Map pattern is missing several keys reports the first one written in the pattern.

A message that shows a value, such as the one for no matching arm, renders it as [`global@to_string`] does:

```frost
match [1, 2] {
    [a] => a,
}
#= {raises: 'No match arm matches the value: [ 1, 2 ]'}
```

## Raising errors

[`global@error`] raises an error whose payload is its argument.

```frost
defn safe_divide(a, b) -> if b == 0: error('cannot divide by zero') else: a / b
safe_divide(10, 0)
#= {raises: 'cannot divide by zero'}
```

An uncaught error's message is its payload: a String as it is, and any other value as [`global@to_string`] renders it.

```frost
error({code: 404})
#= {raises: '{ ["code"]: 404 }'}
```

[`global@assert`] raises an error when its condition is falsy.

There is no `throw` or `raise` statement; raising is a call to `error`.
A `throw` is rejected with the help "Frost has no `throw`; raise an error with `error(value)`", and a `raise` gets the same help, naming `raise`:

```rejected-frost
throw 'cannot divide by zero'
```

```frost
error('cannot divide by zero')
#= {raises: 'cannot divide by zero'}
```

## Catching errors

[`global@try_call`] calls a function and catches any error it raises.
`try_call(f)` calls `f` with no arguments.
`try_call(f, args)` calls it with the elements of the Array `args` as its arguments.

There is no `try` statement.
A `try` block is rejected with the help "Frost has no `try`; to catch an error, call a function with `try_call`, like `try_call(fn -> ...)`":

```rejected-frost
try {
    risky()
} catch e {
    0
}
```

`try_call` gives a Map telling success from failure.
When the function returns, `ok` is `true` and `value` is what it returned.
When it raises, `ok` is `false`, `error` is the error's payload, and `trace` names the functions the error propagated out of, innermost first.
The entry for [`global@try_call`] gives the result in full:

```frost
def returned = try_call(fn a, b -> a - b, [10, 3])
def raised = try_call(fn -> 1 / 0)
[returned.ok, returned.value, raised.ok, raised.error]
#= {result: [true, 7, false, 'Division by zero']}
```

### What `try_call` catches

`try_call` catches every runtime error raised in calling its function, however deep: in nested calls, in callbacks of globals such as [`global@map`], and in patterns and arms.
It does not catch errors raised before it runs.
Its arguments are computed first, so an error computing the function or the argument Array is not caught:

```frost
try_call(fn x -> x, [error('in the arguments')])
#= {raises: 'in the arguments'}
```

[`lang.modules`] gives the errors an import raises.
`try_call` cannot catch [`global@fatal`] (see "Ending a run").

### Nesting and raising again

The innermost `try_call` around an error catches it.
An enclosing one sees the inner result as an ordinary success:

```frost
def outer = try_call(fn -> try_call(fn -> error('inner')))
[outer.ok, outer.value.ok, outer.value.error]
#= {result: [true, false, 'inner']}
```

To pass a caught error on, raise its payload again with `error`.
The enclosing `try_call` then catches the same payload:

```frost
def outer = try_call(fn -> {
    def inner = try_call(fn -> error({code: 1}))
    error(inner.error)
})
outer.error
#= {result: {code: 1}}
```

### After a caught error

A caught error does not stop the script: what follows the `try_call` runs as usual.
Catching undoes nothing.
Effects before the error stay, and those that would follow it within the call never happen:

```frost
def outcome = try_call(fn -> {
    print('before')
    error('stop')
    print('after')
})
print('outside')
outcome.error
#= {result: 'stop', printed: ['before', 'outside']}
```

## Ending a run

[`global@fatal`] ends the script's run with its argument, a value of any type.
Nothing runs after it, and `try_call` cannot catch it, even around a callback that calls it:

```frost
def outcome = try_call(fn -> map([1, 2, 3], fn x -> if x == 2: fatal('bad element') else: x))
[outcome.ok, 'unreached']
#= {raises: 'bad element'}
```

The host decides what the value means.
The `frost` command prints a String as its message.

A `fatal` in an imported module ends only that module's run ([`lang.modules`] gives the error the importer receives).

## Compile errors

A compile error rejects the whole script: nothing runs, not even the statements before the error.
Here the last line is rejected with "`missing` is not defined", and the call of [`global@print`] before it never runs:

```rejected-frost
print('never printed')
def x = 1
x + missing
```

Compile errors are found in all of a script, including code that would never run.
A name that is not defined ([`lang.bindings`]), an Int literal out of range ([`lang.types.numbers`]), an invalid escape ([`lang.types.text`]), and a chained comparison ([`lang.operators`]) are each rejected even in a branch never taken.

### Diagnostics

A compile error, a warning, and advice are each a diagnostic.
A diagnostic states its message and points into the source with one or more labels.
Many also name their kind with a short code, such as `unbound name`.
Many carry a help line.
A label or help line often states the correct form, such as the label "join comparisons with `and`, like `a < b and b < c`".
Some carry a note pointing to related source, such as where a name was first bound.

| Severity | Meaning |
|---|---|
| Error | The script is rejected and nothing runs |
| Warning | The script runs as written; the warning points out a likely mistake |
| Advice | The script runs as written; the advice suggests a clearer form |

Syntax carried over from another language is rejected with a help line pointing to the Frost form, as for `throw` and `try` above.
Such help only explains an error the code is rejected with anyway; each construct's page shows its own.

## Warnings

A warning, like advice, never stops a script and never changes what it does.
A host may show warnings, or turn them off.

| Code | Severity | Reported for | See |
|---|---|---|---|
| `unused binding` | Warning | A bound name that nothing reads | "Unused bindings", below |
| `type name binding` | Warning | A type or category name, such as `String`, bound as a name | [`lang.lexical`] |
| `consecutive minus` | Warning | Minus signs with no space between, such as `--x` | [`lang.operators`] |
| `lambda in abbreviated lambda` | Advice | An abbreviated lambda holding a lambda | [`lang.functions`] |

### Unused bindings

A name bound by `def` (in any pattern), by `defn`, or by a `match` arm's pattern is warned of when nothing in its scope reads it.
The message is "`x` is never used".
A read anywhere counts, even in code that never runs:

```frost
def unused = 1
def used = 2
if false: used else: 0
#= {result: 0}
```

Here `unused` is warned of, and `used` is not.

These are never warned of:

- a lambda's parameters, and a `defn`'s;
- a named lambda's function name;
- the discard `_`;
- a name exported with `export` ([`lang.modules`]);
- a name under an optional Map key, such as `{a?}` ([`lang.patterns`]).

A `defn` whose name is read only inside its own body is warned of: a recursive call is not a use.

## Printing

[`global@print`] writes its argument as a line of output and gives `null`.
A String is written as its text; any other value as [`global@to_string`] renders it.
Prints happen in the order they run.

```frost
print('hello')
print([1, 'a'])
print({b: 2, a: 1})
#= {result: null, printed: ['hello', '[ 1, "a" ]', '{ ["a"]: 1, ["b"]: 2 }']}
```

A Map prints its entries in key order ([`lang.types.collections`]).
The host decides where printed text goes; the `frost` command writes it to standard output.
A script that binds its own `print` calls that one instead ([`lang.bindings`]).

[`global@mprint`] prints a String filled in from a Map, as [`global@mformat`] fills it.
[`global@pretty`] and [`global@debug_dump`] render a value as a String for display.
