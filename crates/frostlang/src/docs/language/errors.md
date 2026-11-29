# Errors

What happens when a script goes wrong, and how to raise and catch errors.
This page also covers ending a run with `fatal`, compile errors, and warnings and advice.

## Runtime errors

A runtime error happens while a script runs: for example, a division by zero, or a call to [`global@error`].
Every error carries a value, its *payload*.
For an error the language raises, the payload is a message String.
For `error`, it is the value passed in.

An error that nothing catches stops the script.
The host, the application that runs the script, receives that error instead of the script's value ([`lang.overview`]).
Nothing after the error runs, but effects from before it, such as printed text, remain:

```frost
print('before')
1 / 0
print('after')
#= {raises: 'Division by zero', printed: ['before']}
```

An error passes up through every function call it was raised in, until something catches it or it stops the script.
That includes a global ([`lang.overview`]), such as [`global@map`] or [`global@reduce`], that called one of the script's functions.
Here the error raised by `check` passes up through `reduce`:

```frost
defn check(n) -> if n < 0: error('negative') else: n

defn total(xs) -> reduce(xs, 0, fn (sum, x) -> sum + check(x))

total([1, -2, 3])
#= {raises: 'negative'}
```

### What raises

Besides [`global@error`] and a failed [`global@assert`], these are the most common causes of a runtime error.
The language raises a runtime error when:

- an operator gets a type it does not accept, a division or modulus is by zero, or two values that have no order are compared with `<`, `<=`, `>`, or `>=` ([`lang.operators`]);
- an Int operation overflows ([`lang.types.numbers`]);
- a call is made to a value that is not a function ([`lang.expressions`]), or with the wrong number of arguments ([`lang.functions`]);
- field access names a key that the Map does not have, or is used on a value that is not a Map ([`lang.expressions`]);
- a value that cannot be indexed is indexed, or an index has the wrong type, or a value whose type cannot be a Map key is used as one ([`lang.types.collections`]);
- the value in a `def` does not match its pattern ([`lang.patterns`]), or no arm of a `match` matches ([`lang.expressions`]).

A global or a module's function also raises errors of its own, such as for an argument of the wrong type, as its entry describes.

### Errors from patterns and arms

Some parts of a pattern run code: a computed key such as `[k]` in `{[k]: v}`, a value pattern such as `(x)`, and an interpolation in a format String pattern, such as `${prefix}` in `$'${prefix}-1'`, which reads an existing name.
So does an arm's guard (`if:`).
If one of them raises an error, the error passes up at once.
It does not count as the arm not matching, so no other arm or `|` alternative is tried:

```frost
match 1 {
    _ if: error('the guard raised') => 'first',
    _ => 'fallback',
}
#= {raises: 'the guard raised'}
```

### Error messages

A runtime error's message names the types involved, and the function, key, or argument position where that helps.
Its wording may change, so a script should not depend on it.

## Raising errors

[`global@error`] raises an error.
Its argument, which may be of any type, becomes the error's payload:

```frost
defn check_qty(qty) -> if qty < 1: error('quantity must be at least 1') else: qty

check_qty(0)
#= {raises: 'at least 1'}
```

When nothing catches an error, the host gets a message made from its payload: a String as it is, any other value the way [`global@to_string`] writes it:

```frost
error({code: 404})
#= {raises: '{ ["code"]: 404 }'}
```

[`global@assert`] raises an error when its condition is falsy.

## Catching errors

[`global@try_call`] calls a function and catches any error it raises.
`try_call(f)` calls `f` with no arguments.
`try_call(f, args)` calls it with the elements of the Array `args` as its arguments.

`try_call` returns a Map saying whether the call succeeded.
When the function returns, `ok` is `true` and `value` is what it returned.
When it raises, `ok` is `false` and `error` is the error's payload:

```frost
def returned = try_call($($1 - $2), [10, 3])
def raised = try_call(fn -> error('failed'))
[returned.ok, returned.value, raised.ok, raised.error]
#= {result: [true, 7, false, 'failed']}
```

The entry for [`global@try_call`] describes the result in full.

### What `try_call` catches

`try_call` catches every runtime error raised while its function runs, however deep, including the errors an import raises ([`lang.modules`]).

Its arguments are computed before it starts, so an error while computing the function or the argument Array is not caught:

```frost
try_call(fn x -> x, [error('in the arguments')])
#= {raises: 'in the arguments'}
```

### Nesting and raising again

To pass a caught error on to an outer `try_call`, raise its payload again with `error`:

```frost
def outer = try_call(fn -> {
    def inner = try_call(fn -> error({code: 1}))
    error(inner.error)
})
outer.error
#= {result: {code: 1}}
```

## Ending a run

[`global@fatal`] stops the whole run at once, for a script that cannot continue.
Unlike an error, it cannot be caught, however deep the call:

```frost
defn check(x) -> if x == 2: fatal('bad element') else: x

def outcome = try_call(fn -> [1, 2, 3] @ map(check))
[outcome.ok, 'unreached']
#= {raises: 'bad element'}
```

`fatal` takes one argument, of any type.
The host receives it instead of the script's value, as it would an uncaught error, and can tell that the script called `fatal`.
The host decides what to do with it.
For example, the `frost` command ([`lang.overview`]) writes a String to standard error and exits with a failure status.

A `fatal` in an imported module ends only that module's run.
The call to `import` then raises an ordinary error, which the importer can catch with `try_call` ([`lang.modules`]).

## Compile errors

A compile error rejects the whole script.
Nothing runs, not even the statements before the error.
Here the last line is rejected because `missing` is not defined, so the [`global@print`] call before it never runs:

```rejected-frost
print('never printed')
def x = 1
x + missing
```

The whole script is checked before any of it runs, so code that would never run is checked too.
For example, these are rejected even in a branch that is never taken: a name that is not defined ([`lang.bindings`]), an Int literal out of range ([`lang.types.numbers`]), an invalid escape ([`lang.types.text`]), and a chained comparison ([`lang.operators`]).

A compile error points to the place in the source it is about.
Many also say what to write instead.
Some point to related code, such as where a name was first bound.

## Warnings and advice

Before a script runs, the language may also report problems that do not stop it.
A *warning* points out code that is likely a mistake.
*Advice* suggests a clearer way to write something.
Like a compile error, each points to the place in the source it is about, and often says what to write instead.
A host may show warnings and advice, or leave them out.

The language warns about:

- a bound name that nothing reads (see "Unused bindings", below);
- a type name such as `String`, or a type category name such as `Numeric`, bound as a name ([`lang.lexical`]);
- minus signs with no space between them, such as `--x` ([`lang.operators`]).

It gives advice when an abbreviated lambda contains a `fn` lambda ([`lang.functions`]).

### Unused bindings

A name bound by `def` (in any pattern), by `defn`, or by a `match` arm's pattern gets a warning when nothing in its scope reads it.
Any read counts, even in code that never runs:

```frost
def unused = 1
def used = 2
if false: used else: 0
#= {result: 0}
```

Here `unused` gets a warning, and `used` does not.

These never get the warning:

- the parameters of a lambda or a `defn`;
- a named lambda's function name;
- `_` alone, the discard (a name such as `_unused` still gets the warning);
- a name exported with `export` ([`lang.modules`]);
- a name under an optional Map key, such as `{a?}` ([`lang.patterns`]).

A `defn` whose name is used only inside its own body still gets the warning: a recursive call does not count as a use.
