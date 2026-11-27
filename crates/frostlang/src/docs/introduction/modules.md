# Modules and the standard library

So far every example has lived in one script, using only the globals.
This page shows how to use modules.
You will import modules from the standard library, split your own code across files with `export` and `import`,
and write a script that works both as a module and as a tool you run.
At the end, the shop's helpers move into a module of their own.

## Importing a module

The global [`global@import`] loads a module by name.
For a module such as `std.math`, it gives a Map.
Its keys are the names the module offers:

```frost
def math = import('std.math')
math.sqrt(16)
#= {result: 4.0}
```

You can also import a single name from a module.
Put a dot and the name after the module's name.
This imports just the function [`std.math.sqrt`]:

```frost
def sqrt = import('std.math.sqrt')
sqrt(16)
#= {result: 4.0}
```

Since the module is a Map, a Map pattern in `def` can pick out the functions you need (as in [Arrays and Maps](frost:intro.collections)):

```frost
def {sqrt, cbrt} = import('std.math')
[sqrt(16), cbrt(27)]
#= {result: [4.0, 3.0]}
```

`import` is a function, not a keyword, so you call it like any function.
An import statement like those in other languages does not work:

```rejected-frost
import std.math
```

Write `def math = import('std.math')` instead.

## The standard library

The standard library's modules live under `std`:

- [`std.math`]: square roots, powers, rounding, trigonometry, and more.
- [`std.string`]: more tools for Strings, such as padding, prefixes, and character tests.
- [`std.encoding`]: Base64, hex, and URL encodings, and number formatting.
- [`std.fs`]: files and directories.
- [`std.os`]: the environment, the clock, and running other programs.
- [`std.regex`]: regular expressions.
- [`std.time`]: durations in seconds, minutes, days, and other units.
- [`std.random`]: random numbers.
- [`std.bits`]: bitwise operations and wrapping arithmetic.

Extension modules live under `ext`.
They are not part of the language; a host adds them.
For example, `ext.formats` reads and writes data formats such as JSON and YAML.

The host decides which modules a script can import.
The `frost` command lets a script import the whole standard library and every extension that comes with it.
A host that embeds Frost may offer fewer modules, or none at all.

Two of these modules can tidy up the shop's receipt.
The pear's coupon halves its price, so it costs `3 * 0.5`, but the shop charges whole amounts.
[`std.math.round`] rounds each amount to a whole number.
[`std.string.pad_right`] and [`std.string.pad_left`] line up the columns:

```frost
def {round} = import('std.math')
def {pad_left, pad_right} = import('std.string')

defn receipt_line(item, amount) -> {
    def shown = amount @ round() @ to_string()
    item @ pad_right(6) + shown @ pad_left(3)
}

[
    receipt_line('apple', 6),
    receipt_line('pear', 3 * 0.5),
    receipt_line('apple', 10),
]
#= {result: ['apple   6', 'pear    2', 'apple  10']}
```

Each module's page lists everything it offers.

## Exports

A script's exports are the names it shares with the host and with any script that imports it.
To export a name, write `export` before a top-level `def` or `defn`.
Every name that definition binds becomes an export.
(A `def` with a pattern, such as `export def {width, height} = size`, exports both `width` and `height`.)
In its own script, an export is still an ordinary binding:

```frost
export defn line_total(order) -> order.qty * order.price
export def free_shipping_over = 20

line_total({item: 'apple', qty: 3, price: 2})
#= {result: 6}
```

`export` works only at the top level of a script.
For example, you cannot use it inside a function or a `do` block.

## Splitting code across files

Any script can be a module.
A file module is a script saved in a file, which another script imports by name.
Here are the shop's helpers, moved into `shop.frst`:

```frost illustrative
# shop.frst
export defn line_total(order) -> order.qty * order.price

export defn describe(order) -> $'${order.qty} x ${order.item}: ${line_total(order)}'
```

A report script in the same directory imports the module.
`import` gives a Map, and the script calls the module's exports through it.
As on [Working through collections](frost:intro.iteration), [`global@plus`] adds up the totals:

```frost illustrative
# report.frst
def shop = import('shop')

def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
]

orders @ map(shop.describe) @ each(print)

def total = orders @ map(shop.line_total) @ reduce(0, plus)
print($'total: ${total}')
```

Running `frost report.frst` prints `3 x apple: 6`, `1 x pear: 3`, `5 x apple: 10`, and `total: 19`.

When you import a file module, you get a Map of its exports and nothing else.
Names the module binds without `export` are not in the Map.
They stay private to the module, but its exported functions can still use them.
The module's value as a script (see [Values and names](frost:intro.basics)) is not in the Map either: importing ignores it.

For `import('shop')`, the `frost` command looks for a file named `shop.frst`.
It searches these directories, in order:

1. the directory of the script it runs;
2. the working directory;
3. each directory listed in the environment variable `FROST_MODULE_PATH`.

A dotted name looks inside directories: `import('lib.shop')` finds `lib/shop.frst`.
A module's own imports search the same list of directories.
They never search relative to the module's own file.
So if `shop.frst` moves to `lib/` beside a `lib/helpers.frst`, it imports that file as `import('lib.helpers')`, not `import('helpers')`.

The host decides how often a module's top level runs, and it may run more than once.
So keep a module's top level to definitions: its exports, and any helpers they use.
Put printing, reading files, and other work in the module's functions, or in the script that imports it.

## Run directly, or imported

A script can be both a module and a tool you run.
[`global@imported`] tells the script which one is happening.
`imported()` gives `true` when the script is being imported, and `false` when it is run directly.
So code under `if not imported():` runs only when the script is run directly:

```frost
export defn line_total(order) -> order.qty * order.price

if not imported(): print(line_total({item: 'apple', qty: 3, price: 2}))
#= {result: null, printed: ['6']}
```

When you run this script directly, it prints a sample line total.
When another script imports it, it prints nothing, and the importer gets only `line_total`.

## Command-line arguments

The `frost` command binds a name for the script it runs: `args`.
It is an Array of Strings.
The first element is the script's path, as written on the command line.
The rest are the arguments that follow it.
Run as `frost greet.frst Ada`, this script prints `hello, Ada`:

```frost illustrative
# greet.frst
def name = args[1] or 'stranger'
print($'hello, ${name}')
```

Run as just `frost greet.frst`, it prints `hello, stranger`:
indexing past the end of an Array gives `null`, so `or` supplies the default.

`args` comes from the `frost` command, not from the language.
Only the script that `frost` runs has it; the modules that script imports do not.
A script run by another host has no `args` unless that host provides one.
[`lang.overview`] tells how a host runs a script and gives it values.

## Where next

That's most of the language!
Frost's core is small on purpose, and the rest is in its globals and modules.
From here:

- The language reference, starting with [`lang.overview`], gives every rule and edge case this tour skipped.
  [`lang.modules`] has the whole story of `export` and `import`.
- Each global has its own entry, such as [`global@map`] and [`global@try_call`].
- Each `std` module has its own page, such as [`std.math`] and [`std.string`].
