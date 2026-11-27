# When things go wrong

Sooner or later, every script meets a value it did not expect.
This page shows what happens then and how to cope: the errors Frost raises and what their messages tell you, the values that come back `null` instead, how to raise errors of your own and catch errors with `try_call`, and the compile errors and warnings that turn up before a script runs at all.
Along the way, the shop learns to read its orders from lines of text, and to set aside the lines it cannot read.

## Runtime errors

A runtime error is raised while a script runs.
Unless something catches it, it ends the script, and nothing after it runs:

```frost
print('checking out')
10 / 0
print('done')
#= {raises: 'Division by zero', printed: ['checking out']}
```

The message says what went wrong.
An operator given the wrong types names them, so you know what to convert:

```frost
'total: ' + 3
#= {raises: 'Cannot add incompatible types: String + Int'}
```

Many messages add a hint.
Field access to a key the Map lacks suggests a key close to it, if there is one:

```frost
def order = {item: 'apple', qty: 3, price: 2}
order.qyt
#= {raises: 'Map has no value at key "qyt"; did you mean "qty"?'}
```

Calling a function with the wrong number of arguments, a `def` whose pattern does not match, and a `match` with no matching arm each raise an error too.
[`lang.errors`] lists every cause, with its message.

## Bad input gives `null`

Not every problem is an error.
Some operations give `null` when there is nothing sensible to give, and leave the decision to you.
Indexing a Map with a key it lacks is one; the conversions from text are another.
[`global@to_int`] reads an Int from a String, and gives `null` for a String that holds no Int.
[`global@to_float`] does the same for a Float:

```frost
[to_int('3'), to_int('x'), to_float('2.5'), to_float('x')]
#= {result: [3, null, 2.5, null]}
```

So pair a conversion with `or` for a default, or with a check:

```frost
to_int('lots') or 1
#= {result: 1}
```

## Raising errors

[`global@error`] raises an error carrying the value you give it.
Usually that is a String message:

```frost
defn check_qty(qty) -> if qty < 1: error('a quantity must be at least 1') else: qty
check_qty(0)
#= {raises: 'a quantity must be at least 1'}
```

`error` accepts a value of any type ([`lang.types`]), not only a String.
A Map such as `{code: 404, reason: 'not found'}` carries details that code catching the error can read, as "Catching errors" below shows.

There is no `throw` statement.
A `throw` is rejected with the help "Frost has no `throw`; raise an error with `error(value)`":

```rejected-frost
throw 'a quantity must be at least 1'
```

Here is the shop's reader for one line of text, such as `'apple,3,2'`.
It splits the line with [`global@split`], binds the three parts with an Array pattern, and converts the numbers with `to_int`, raising an error for any number it cannot read:

```frost
defn parse_line(line) -> {
    def [item, qty_text, price_text] = split(line, ',')
    {
        item,
        qty: to_int(qty_text) or error($'bad quantity: ${qty_text}'),
        price: to_int(price_text) or error($'bad price: ${price_text}'),
    }
}
[parse_line('apple,3,2'), parse_line('pear,1,3')]
#= {
#=     result: [
#=         {item: 'apple', qty: 3, price: 2},
#=         {item: 'pear', qty: 1, price: 3},
#=     ],
#= }
```

A line with a bad quantity raises the error that `parse_line` makes:

```frost
defn parse_line(line) -> {
    def [item, qty_text, price_text] = split(line, ',')
    {
        item,
        qty: to_int(qty_text) or error($'bad quantity: ${qty_text}'),
        price: to_int(price_text) or error($'bad price: ${price_text}'),
    }
}
parse_line('pear,x,3')
#= {raises: 'bad quantity: x'}
```

A line with too few parts raises too, because the `def` pattern does not match; the batch example in "Catching errors" shows one.

## Checking with `assert`

[`global@assert`] raises an error when its condition is falsy.
Its second argument, the message, is optional:

```frost
def qty = 0
assert(qty > 0, 'qty must be positive')
#= {raises: 'Failed assertion: qty must be positive'}
```

## Catching errors

[`global@try_call`] calls a function and catches any error it raises.
`try_call(f)` calls `f` with no arguments, and `try_call(f, [args])` calls it with the elements of the Array as its arguments.
It gives a Map:

- when the function returns, `ok` is `true` and `value` is what it returned;
- when it raises, `ok` is `false` and `error` is the value the error carries.

```frost
def fine = try_call(fn a, b -> a / b, [10, 2])
def broken = try_call(fn a, b -> a / b, [10, 0])
[fine.ok, fine.value, broken.ok, broken.error]
#= {result: [true, 5, false, 'Division by zero']}
```

When the function raises, the Map holds a little more, such as a trace of where the error was raised; the entry for [`global@try_call`] has the details.
An error raised with a Map arrives as that Map, ready to read:

```frost
def outcome = try_call(fn -> error({code: 404, reason: 'not found'}))
outcome.error.code
#= {result: 404}
```

There is no `try` block.
One is rejected with the help "Frost has no `try`; to catch an error, call a function with `try_call`, like `try_call(fn -> ...)`":

```rejected-frost
try {
    parse_line('pear,x,3')
} catch e {
    null
}
```

A caught error does not end the script: what follows the `try_call` runs as usual.
Catching undoes nothing, so anything printed before the error stays printed.

Now the shop can read a whole batch of lines.
[`global@map`] sends each line through `try_call`.
[`global@filter`] then splits the results in two: each bad line is reported with [`global@each`] and [`global@print`], and the good orders are kept:

```frost
defn parse_line(line) -> {
    def [item, qty_text, price_text] = split(line, ',')
    {
        item,
        qty: to_int(qty_text) or error($'bad quantity: ${qty_text}'),
        price: to_int(price_text) or error($'bad price: ${price_text}'),
    }
}
def input = ['apple,3,2', 'pear,x,3', 'apple,5', 'pear,1,3']
def results = input @ map(fn line -> try_call(parse_line, [line]))
results @ filter(fn r -> not r.ok) @ each(fn r -> print(r.error))
results @ filter(fn r -> r.ok) @ map(fn r -> r.value)
#= {
#=     result: [
#=         {item: 'apple', qty: 3, price: 2},
#=         {item: 'pear', qty: 1, price: 3},
#=     ],
#=     printed: [
#=         'bad quantity: x',
#=         'Pattern does not match: expected an Array of exactly 3 elements',
#=     ],
#= }
```

The line `'apple,5'` has only two parts, so its error comes from the pattern, not from `parse_line`'s own checks; `try_call` catches both kinds alike.

## Ending the run

[`global@fatal`] ends the script's run at once, and `try_call` cannot catch it.
Use it when the run must stop no matter what; [`lang.errors`] says more.

## Compile errors

Some mistakes are found before a script runs.
A script that cannot compile does not run at all, not even its first line.
Here the second `def qty` is rejected with "`qty` is already bound", so nothing is printed:

```rejected-frost
print('starting')
def qty = 3
def qty = 4
```

The diagnostic points at the problem, and often says the fix.
A chained comparison such as `1 < qty < 10` is rejected with "comparison operators cannot chain or mix", and the diagnostic gives the fix: "join comparisons with `and`, like `a < b and b < c`".
A misspelled name, such as `pritn`, is rejected with "`pritn` is not defined".

## Warnings

A warning points out a likely mistake, but does not stop the script, and does not change what it does.
The `frost` command shows each warning when it runs a script.
A name that is bound and never used warns "`unused` is never used", with the help "remove it, or bind `_` instead".
This script still runs, and its value is `2`:

```frost
def unused = 1
2
#= {result: 2}
```

[`lang.errors`] covers runtime errors, compile errors, and warnings in full, and [`lang.patterns`] covers the patterns whose mismatches raise.
Next, [Modules and the standard library](frost:intro.modules) shows how a script reaches beyond itself, to the standard library and to other files.
