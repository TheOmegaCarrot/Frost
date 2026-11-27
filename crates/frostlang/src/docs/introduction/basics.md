# Values and names

This page covers the everyday values: numbers, text, `true` and `false`, and `null`.
You will name them with `def`, do arithmetic, build Strings, and print.
We also start the tour's running example here: the orders of a small shop.
This page uses the values from one line item of an order: an item, a quantity, and a price.
As on the welcome page, the comment after each example shows the script's value.
The last section of this page says exactly what that value is.

## Simple values

Every value has a type.
These are the simple ones, each with a literal:

- **Null**: `null`, the one value that stands for "nothing here".
- **Bool**: `true` and `false`.
- **Int**: whole numbers, such as `3` and `-40`.
- **Float**: numbers with a fractional part, such as `2.5`.
- **String**: text, between single or double quotes: `'apple'` or `"pear"`.

[`global@type`] gives a value's type as a String.
The example below puts several calls inside square brackets, which make an Array: a list of values.
The examples on this page use an Array this way to show several values at once.

```frost
[type(null), type(true), type(3), type(2.5), type('apple'), type("it's")]
#= {result: ['Null', 'Bool', 'Int', 'Float', 'String', 'String']}
```

Single and double quotes make the same kind of String.
A double-quoted String can contain a single quote, as in `"it's"`.
A single-quoted String can contain a double quote, as in `'say "hi"'`.

Frost has a few more types.
Bytes hold raw binary data.
An Opaque is a value made by the host (the program running the script) or by a module built into it, not by Frost code.
A script can pass an Opaque along, but cannot look inside it.
See [`lang.types`] for both.
Arrays, Maps, and Functions get pages of their own later in the tour.

## Naming values

`def` binds a name to a value:

```frost
def item = 'apple'
def qty = 3
def price = 2

qty * price
#= {result: 6}
```

Once bound, a name cannot be changed.
There is no assignment: `=` appears only in a `def`.
So the second line below, common in other languages, is rejected:

```rejected-frost
def price = 2
price = price - 1
```

Writing `def price = price - 1` is rejected too.
In one scope, such as the top level of a script, a name can be bound only once.
Functions and blocks have scopes of their own; [`lang.bindings`] covers scopes in full.
Instead, bind the new value to a new name:

```frost
def price = 2
def sale_price = price - 1
[price, sale_price]
#= {result: [2, 1]}
```

Values never change either.
An operation such as `price - 1` builds a new value.
This matters more for values that hold other values, so the [Arrays and Maps](frost:intro.collections) page returns to it.

## Arithmetic

The arithmetic operators are `+`, `-`, `*`, `/`, and `%` (remainder).
They follow the usual precedence: `*`, `/`, and `%` come before `+` and `-`.
Parentheses group as usual:

```frost
[2 + 3 * 4, (2 + 3) * 4, 10 - 4 - 3, 8 % 3]
#= {result: [14, 20, 3, 2]}
```

Dividing one Int by another gives an Int, and drops any remainder.
For `+`, `-`, `*`, and `/`, if either operand is a Float, the result is a Float:

```frost
[7 / 2, 7 / 2.0, 3 * 1.5, 1 + 2.0]
#= {result: [3, 3.5, 4.5, 3.0]}
```

`%` works on Ints only: a Float operand raises an error.

An Int has a fixed range.
If arithmetic goes past it, Frost raises an error instead of wrapping around; see [`lang.types.numbers`].
[`lang.operators`] lists every operator.

## Strings

`+` joins two Strings into a new one.
[`global@len`] counts the characters in a String:

```frost
def item = 'apple'
[item + ' pie', len(item)]
#= {result: ['apple pie', 5]}
```

`+` does not turn a number into text for you.
Adding a number to a String raises an error:

```frost
'qty: ' + 3
#= {raises: 'incompatible types'}
```

Convert the number first.
[`global@to_string`] turns any value into a String:

```frost
['qty: ' + to_string(3), to_string(2.5), to_string(null), to_string(true)]
#= {result: ['qty: 3', '2.5', 'null', 'true']}
```

## Format Strings

A format String is usually the easier way to build text.
It is a String with a `$` before its opening quote.
Each `${...}` in it holds an expression, and the value of that expression goes into the text.
Here is the text for that line item, as a receipt might show it:

```frost
def item = 'apple'
def qty = 3
def price = 2

$'${qty} x ${item}: ${qty * price}'
#= {result: '3 x apple: 6'}
```

Any expression can go inside `${...}`.
Its value is turned into text just as `to_string` turns it.
A `$` that is not followed by `{` is ordinary text.

In a String, a backslash starts an escape, such as `\n` for a line break.
Frost also has raw Strings, where a backslash is just a backslash, and multiline Strings, which span several lines; see [`lang.types.text`].

## Printing

[`global@print`] writes a line of output.
A String prints as its text.
Any other value prints the way `to_string` shows it:

```frost
def qty = 3

print('apple')
print(qty)
print([qty, 'apple'])
#= {result: null, printed: ['apple', '3', '[ 3, "apple" ]']}
```

Inside an Array, a String shows in double quotes, so the String `'3'` and the Int `3` look different.

`print` returns `null`.
The script above ends with a `print` call, so its value is `null`.
What a script prints is separate from its value.
The line appears when `print` runs, and the script's value is still the value of its last statement:

```frost
def qty = 3
def price = 2

print($'${qty} x apple: ${qty * price}')
qty * price
#= {result: 6, printed: ['3 x apple: 6']}
```

## Statements and lines

A script is a series of statements, run in order.
A line break ends a statement, so most scripts have one statement per line.
A `;` also separates statements, so several can share a line:

```frost
def qty = 3; def price = 2
qty * price
#= {result: 6}
```

Inside parentheses or square brackets, a line break does not end a statement.
The same is true inside a Map's braces, which come later.
So a long expression can be split across lines inside brackets.
A line that starts with `@` or `.` also continues the line before it.
As the welcome page showed, `@` passes the value on its left to the call on its right, so `prices @ len()` is `len(prices)`.
A `.` reads an entry of a Map, as you will see with Maps.
This example splits an Array inside its brackets, and continues a line with `@`:

```frost
def prices = [2, 3,
    5, 8]

def count = prices
    @ len()

[prices, count]
#= {result: [[2, 3, 5, 8], 4]}
```

A line that starts with `->` continues too, as you will see with functions.
See [`lang.lexical`] for all the rules about line breaks.

## The script's value

A script's value is the value of its last statement, if that statement is an expression.
The values of earlier expressions are thrown away:

```frost
'first'
'second'
1 + 2
#= {result: 3}
```

A `def` is a statement, not an expression, so it has no value.
A script whose last statement is a `def` has the value `null`:

```frost
def item = 'apple'
def label = item + ' pie'
#= {result: null}
```

[`lang.overview`] says more about what a script is and how it runs.

Next, [Making decisions](frost:intro.decisions) uses these values to choose what a script does.
