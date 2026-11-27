# Modules and the standard library

So far every example has lived in one script, using only the globals.
This page reaches further: importing modules from the standard library, splitting your own code across files with `export` and `import`,
and letting one script serve both as a module and as a tool you run.
It closes the tour by moving the shop's helpers into a module of their own.

## Importing a module

The global [`global@import`] loads a module by name.
For a standard library module, it gives a Map, whose keys are the names the module offers:

```frost
def math = import('std.math')
math.sqrt(16)
#= {result: 4.0}
```

You can also import a single function, such as [`std.math.sqrt`], by adding its name to the module's:

```frost
def sqrt = import('std.math.sqrt')
sqrt(16)
#= {result: 4.0}
```

Since the module is a Map, a Map pattern in `def` picks out the functions you need (as in [Arrays and Maps](frost:intro.collections)):

```frost
def {sqrt, cbrt} = import('std.math')
[sqrt(16), cbrt(27)]
#= {result: [4.0, 3.0]}
```

`import` is a function, not a keyword.
An import statement in the style of another language is rejected,
with the help "load a module by calling `import`: `def math = import('std.math')`":

```rejected-frost
import std.math
```

## The standard library

The standard library's modules live under `std`:

- [`std.math`]: square roots, powers, rounding, trigonometry, and the like.
- [`std.string`]: more for Strings, such as padding, prefixes, and character tests.
- [`std.encoding`]: Base64, hex, and URL encodings, and number formatting.
- [`std.fs`]: files and directories.
- [`std.os`]: the environment, the clock, and running other programs.
- [`std.regex`]: regular expressions.
- [`std.time`]: durations in seconds, minutes, days, and other units.
- [`std.random`]: random numbers.
- [`std.bits`]: bitwise operations and wrapping arithmetic.

Extension modules live under `ext`, such as the data formats of `ext.formats`.
The host decides what a script may import.
The `frost` command makes the whole standard library and every extension that comes with it importable,
while a host embedding Frost may offer less, or nothing at all.

Two of these tidy up the shop's receipt.
The pear's coupon halves its price, but the shop charges whole amounts.
[`std.math.round`] rounds each line, and [`std.string.pad_right`] and [`std.string.pad_left`] line up the columns:

```frost
def {round} = import('std.math')
def {pad_left, pad_right} = import('std.string')
defn receipt_line(item, amount) -> pad_right(item, 6) + pad_left(to_string(round(amount)), 3)
[receipt_line('apple', 6), receipt_line('pear', 3 * 0.5), receipt_line('apple', 10)]
#= {result: ['apple   6', 'pear    2', 'apple  10']}
```

Each module's page lists everything it offers.

## Exports

`export` before a top-level `def` or `defn` makes the names it binds exports:
the values a host, or a script importing this one, can get at.
An export is still an ordinary binding in its own script:

```frost
export defn line_total(order) -> order.qty * order.price
export def free_shipping_over = 20
line_total({item: 'apple', qty: 3, price: 2})
#= {result: 6}
```

`export` belongs at the top level only, not inside a function or a `do` block.

## Splitting code across files

Any script can be a module.
A file module is a script in a file, which another script imports by name.
Here are the shop's helpers, moved into `shop.frst`:

```frost illustrative
# shop.frst
export defn line_total(order) -> order.qty * order.price
export defn describe(order) -> $'${order.qty} x ${order.item}: ${line_total(order)}'
```

A report script beside it imports the module, and calls its exports through the Map that `import` gives:

```frost illustrative
# report.frst
def shop = import('shop')
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
]
orders @ each(fn order -> print(shop.describe(order)))
print($'total: ${orders @ map(shop.line_total) @ reduce(0, plus)}')
```

Running `frost report.frst` prints `3 x apple: 6`, `1 x pear: 3`, `5 x apple: 10`, and `total: 19`.

Importing a file module gives the Map of its exports.
The module's value, its last expression, is not part of it, and nothing it binds without `export` is either.

Under the `frost` command, `import('shop')` finds `shop.frst` by searching, in order,
the directory of the script it runs, the working directory, and each directory listed in the environment variable `FROST_MODULE_PATH`.
A dotted name reaches into directories: `import('lib.shop')` finds `lib/shop.frst`.
A module's own imports search those same directories, never relative to the module's file.

A module's top level should do no more than define its exports, since how often it runs is the host's choice.
Printing, reading files, and other work belong in its functions, or in the script that imports it.

## Run directly, or imported

A script can be both a module and a tool you run.
[`global@imported`], called as `imported()`, gives `true` when the script is being imported, and `false` when it is run directly.
Code under `if not imported():` runs only when the script is run directly:

```frost
export defn line_total(order) -> order.qty * order.price
if not imported(): print(line_total({item: 'apple', qty: 3, price: 2}))
#= {result: null, printed: ['6']}
```

Run directly, this script prints a sample line total.
Imported, it only exports `line_total`.

## Command-line arguments

The `frost` command gives the script it runs one more name, `args`:
an Array of Strings, the script as the command line named it, then the arguments after it.
Run as `frost greet.frst Ada`, this prints `hello, Ada`:

```frost illustrative
# greet.frst
def name = args[1] or 'stranger'
print($'hello, ${name}')
```

`args` comes from the `frost` command, not from the language, and belongs to the script it runs, not to the modules that script imports.
A script embedded in another host has no `args` unless that host binds one (see [`lang.overview`]).

## Where next

That's most of the language!
Frost's core is deliberately small, and the rest is in its globals and modules.
From here:

- The language reference, starting with [`lang.overview`], gives every rule and edge case this tour skipped.
  [`lang.modules`] has the whole story of `export` and `import`.
- Each global has its own entry, such as [`global@map`] and [`global@try_call`].
- Each `std` module has its own page, such as [`std.math`] and [`std.string`].
