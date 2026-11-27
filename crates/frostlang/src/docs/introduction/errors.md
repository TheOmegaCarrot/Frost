# When things go wrong

Sooner or later, every script meets a value it did not expect.
This page shows what happens then, and how to cope.
It covers the errors Frost raises, the operations that give `null` instead, raising errors of your own, and catching errors with `try_call`.
It ends with the mistakes Frost finds before a script runs at all: compile errors and warnings.
Along the way, the tour's running example, a small shop's orders, gains a reader: it turns lines of text into orders, and sets aside the lines it cannot read.

## Runtime errors

A runtime error happens while a script runs.
Unless something catches it, it ends the script, and nothing after it runs:

```frost
print('checking out')
10 / 0
print('done')
#= {raises: 'division', printed: ['checking out']}
```

Each error has a message that says what went wrong, and often how to fix it.
Here are two more common errors.
An operator raises an error when it gets types it does not accept, such as a String and an Int:

```frost
'total: ' + 3
#= {raises: 'incompatible'}
```

To build that text from a number, use a format String instead, such as `$'total: ${qty}'`.

Field access, such as `order.qty`, raises an error when the Map has no such key.
The message names the missing key, and may suggest the key you meant:

```frost
def order = {item: 'apple', qty: 3, price: 2}
order.qyt
#= {raises: ['qyt', 'qty']}
```

Calling a function with the wrong number of arguments also raises an error.
So does a `def` whose pattern does not match, and a `match` where no arm matches.

## Bad input gives `null`

Not every problem raises an error.
Some operations give `null` when there is no sensible answer, and let you decide what to do about it.
Indexing a Map with a key it does not have is one: `order['qyt']` gives `null`, where `order.qyt` raises an error.
The conversions from text are another.
[`global@to_int`] reads an Int from a String.
It gives `null` when the String does not hold an Int.
[`global@to_float`] does the same for a Float.
Here are both, given good text and bad:

```frost
[to_int('3'), to_int('x'), to_float('2.5'), to_float('x')]
#= {result: [3, null, 2.5, null]}
```

So check the result before you use it.
Or, to supply a default, pair the conversion with `or`:

```frost
to_int('lots') or 1
#= {result: 1}
```

## Raising errors

[`global@error`] raises an error that carries the value you give it.
Usually that value is a String message:

```frost
defn check_qty(qty) -> if qty < 1: error('a quantity must be at least 1') else: qty

check_qty(0)
#= {raises: 'at least 1'}
```

The value can be of any type ([`lang.types`]), not only a String.
A Map such as `{code: 404, reason: 'not found'}` can carry details, and the code that catches the error can read them (shown below).

Here is the shop's reader for one line of text, such as `'apple,3,2'`.
It splits the line with [`global@split`], and binds the three parts with an Array pattern.
Then it converts the numbers with `to_int`, and raises an error for any number it cannot read:

```frost
defn parse_line(line) -> {
    def [item, qty_text, price_text] = line @ split(',')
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

`or` evaluates its right side only when its left side is `false` or `null`.
So `error(...)` runs only when `to_int` gives `null`, and a good number passes straight through.
For the line `'pear,x,3'`, `to_int('x')` gives `null`, so `parse_line` raises an error that carries `'bad quantity: x'`.
A line with too few parts, such as `'apple,5'`, raises an error too, because the `def` pattern does not match.
Both lines come up again below, when the shop reads a whole batch.

Frost has no `throw` statement, so this is rejected:

```rejected-frost
throw 'a quantity must be at least 1'
```

Call `error` instead: `error('a quantity must be at least 1')`.

## Checking with `assert`

[`global@assert`] checks a condition.
It raises an error when the condition is `false` or `null`, and lets the script go on otherwise.
The optional second argument is the error's message:

```frost
def qty = 0
assert(qty > 0, 'qty must be positive')
#= {raises: 'must be positive'}
```

## Catching errors

[`global@try_call`] calls a function and catches any error it raises.
`try_call(f)` calls `f` with no arguments.
Given an Array as well, it passes the Array's elements as the arguments: `try_call(f, [10, 2])` calls `f(10, 2)`.
It gives a Map:

- when the function returns, `ok` is `true` and `value` is what it returned;
- when it raises, `ok` is `false` and `error` is the value the error carries.

```frost
def fine = try_call(fn (a, b) -> a / b, [10, 2])
def broken = try_call(fn (a, b) -> a / b, [10, 0])

[fine.ok, fine.value, broken.ok]
#= {result: [true, 5, false]}
```

For an error that Frost raises itself, such as this division by zero, `error` is a String message.
When the function raises, the Map can hold more, such as a trace of where the error was raised.
See [`global@try_call`] for the details.
An error raised with a Map arrives as that Map, ready to read:

```frost
def outcome = try_call(fn -> error({code: 404, reason: 'not found'}))

outcome.error.code
#= {result: 404}
```

A caught error does not end the script: what follows the `try_call` runs as usual.
Catching undoes nothing, so anything printed before the error stays printed.

Now the shop can read a whole batch of lines.
[`global@map`] sends each line through `try_call`.
Then two [`global@filter`] calls separate the failures from the successes.
The failures are counted with [`global@len`] and reported with [`global@print`], and the good orders are kept:

```frost
# parse_line, as above
defn parse_line(line) -> {
    def [item, qty_text, price_text] = line @ split(',')
    {
        item,
        qty: to_int(qty_text) or error($'bad quantity: ${qty_text}'),
        price: to_int(price_text) or error($'bad price: ${price_text}'),
    }
}

def input = ['apple,3,2', 'pear,x,3', 'apple,5', 'pear,1,3']
def results = input @ map($(try_call(parse_line, [$])))

def failures = results @ filter($(not $.ok))
print($'skipped ${len(failures)} of ${len(input)} lines')

results
    @ filter($($.ok))
    @ map($($.value))
#= {
#=     result: [
#=         {item: 'apple', qty: 3, price: 2},
#=         {item: 'pear', qty: 1, price: 3},
#=     ],
#=     printed: ['skipped 2 of 4 lines'],
#= }
```

The line `'pear,x,3'` fails at an `or error(...)` check.
The line `'apple,5'` has only two parts, so it fails at the `def` pattern instead.
`try_call` catches both kinds of error the same way.

Frost has no `try` block either, so this is rejected:

```rejected-frost
try {
    parse_line('pear,x,3')
} catch e {
    null
}
```

Instead, put the code that may fail in a lambda, and pass it to `try_call`: `try_call(fn -> parse_line('pear,x,3'))`.

## Ending the script

[`global@fatal`] ends the script immediately.
Unlike an error, it cannot be caught.
Use it for a problem that no code should recover from, such as a missing setting that the whole script needs.
Here `try_call` does not stop it, so the script ends:

```frost
try_call(fn -> fatal('no price list'))
'never reached'
#= {raises: 'price list'}
```

[`lang.errors`] says more about `fatal`.

## Compile errors

Some mistakes are found before a script runs.
A script with a compile error does not run at all, not even its first line.
Here `qty` is bound twice in the same scope, which is not allowed.
So the script never runs, and nothing is printed:

```rejected-frost
print('starting')
def qty = 3
def qty = 4
```

To hold a new value, give it a new name.

A compile error points at the problem, and often says how to fix it.
Two more common ones:

- A chained comparison, such as `1 < qty < 10`, is rejected.
  Join the comparisons with `and` instead: `1 < qty and qty < 10`.
- A name that is not defined, such as a misspelled `pritn`, is rejected.

## Warnings

A warning points out a likely mistake.
It does not stop the script, and it does not change what the script does.
The `frost` command shows each warning when it runs a script.
For example, a name that is bound but never used gets a warning.
Here the `frost` command warns about `unused`, and then runs the script as usual, so its value is `2`:

```frost
def unused = 1
2
#= {result: 2}
```

To clear the warning, remove the unused binding.
Inside a pattern, write `_` for a part you do not need.
Here only `qty` is bound, and it is used, so there is no warning:

```frost
def pair = [3, 2]
def [qty, _] = pair
qty * 2
#= {result: 6}
```

[`lang.errors`] covers runtime errors, compile errors, and warnings in full.
[`lang.patterns`] covers the patterns, including when they do not match.
Next, [Modules and the standard library](frost:intro.modules) shows how a script reaches beyond itself: to the standard library and to other files.
