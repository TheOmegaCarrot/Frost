# Values and names

This page covers the everyday values: numbers, text, `true` and `false`, and `null`.
You will name them with `def`, do arithmetic, build Strings, and print.
Along the way we start the tour's running example, a small shop's orders, with the values of a single order line.

## Simple values

Every value has a type.
These are the simple ones, each with a literal:

- **Null**: `null`, the one value that stands for "nothing here".
- **Bool**: `true` and `false`.
- **Int**: whole numbers, such as `3` and `-40`.
- **Float**: numbers with a fractional part, such as `2.5`.
- **String**: text, between single or double quotes: `'apple'` or `"pear"`.

[`global@type`] names a value's type, as a String:

```frost
[type(null), type(true), type(3), type(2.5), type('apple'), type("it's")]
#= {result: ['Null', 'Bool', 'Int', 'Float', 'String', 'String']}
```

The two quote styles make the same kind of String.
Inside one, the other quote needs no escape, as in `"it's"`.

Frost has a few more types.
Bytes hold raw binary data.
An Opaque is a value a host or a native module makes, never Frost code: a script passes it along but cannot look inside.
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
A second `def` of the same name in the same scope is the compile error "`price` is already bound":

```rejected-frost
def price = 2
def price = 3
```

There is no assignment either: `=` appears only in a `def`.
Reassigning a name is rejected with the help "Frost values are immutable; bind an updated value to a new name with `def`":

```rejected-frost
def price = 2
price = price - 1
```

Do as the help says, and bind a new name:

```frost
def price = 2
def sale_price = price - 1
[price, sale_price]
#= {result: [2, 1]}
```

The values themselves never change either: an operation builds a new value, as `price - 1` did above.
This matters more once values hold other values, so [Arrays and Maps](frost:intro.collections) comes back to it.
[`lang.bindings`] covers bindings in full, including scopes.

## Arithmetic

The arithmetic operators are `+`, `-`, `*`, `/`, and `%` (remainder).
They follow the usual precedence: `*`, `/`, and `%` come before `+` and `-`.
Parentheses group, as you would expect:

```frost
[2 + 3 * 4, (2 + 3) * 4, 10 - 4 - 3, 8 % 3]
#= {result: [14, 20, 3, 2]}
```

Dividing one Int by another gives an Int, dropping any remainder.
For `+`, `-`, `*`, and `/`, when either operand is a Float, the result is a Float:

```frost
[7 / 2, 7 / 2.0, 3 * 1.5, 1 + 2.0]
#= {result: [3, 3.5, 4.5, 3.0]}
```

`%` takes Ints only: a Float operand raises an error.

An Int has a fixed range.
Arithmetic that goes past it raises an error rather than wrapping around; see [`lang.types.numbers`].
[`lang.operators`] lists every operator.

## Strings

`+` joins two Strings into a new one.
[`global@len`] counts a String's characters:

```frost
def item = 'apple'
[item + ' pie', len(item)]
#= {result: ['apple pie', 5]}
```

`+` does not turn a number into text for you.
Adding a number to a String raises an error:

```frost
'qty: ' + 3
#= {raises: 'cannot add incompatible types: String + Int'}
```

Convert first.
[`global@to_string`] renders any value as a String:

```frost
['qty: ' + to_string(3), to_string(2.5), to_string(null), to_string(true)]
#= {result: ['qty: 3', '2.5', 'null', 'true']}
```

## Format Strings

A format String is usually the easier way to build text.
It is a String with a `$` before its opening quote.
Each `${...}` in it holds an expression, and the expression's value is rendered into the text.
Here is the first line of the running example's receipt:

```frost
def item = 'apple'
def qty = 3
def price = 2
$'${qty} x ${item}: ${qty * price}'
#= {result: '3 x apple: 6'}
```

Any expression may go inside `${...}`.
Its value is rendered as `to_string` renders it.
A `$` not followed by `{` is ordinary text.

Frost also has raw Strings, which take backslashes literally, and multiline Strings, which span several lines; see [`lang.types.text`].

## Printing

[`global@print`] writes a line of output.
A String prints as its text; any other value prints as `to_string` renders it:

```frost
def qty = 3
print('apple')
print(qty)
print([qty, 'apple'])
#= {result: null, printed: ['apple', '3', '[ 3, "apple" ]']}
```

`print` gives `null`, which is why the script above has the value `null`.
Printing is an effect: the line is written as the script runs, and the script's value is still the value of its last statement:

```frost
def qty = 3
def price = 2
print($'${qty} x apple: ${qty * price}')
qty * price
#= {result: 6, printed: ['3 x apple: 6']}
```

## Statements and lines

A script is a series of statements, run in order.
A line break ends a statement, so a script usually has one per line.
A `;` also separates statements, so several can share a line:

```frost
def qty = 3; def price = 2
qty * price
#= {result: 6}
```

Inside parentheses or square brackets, a line break does not end a statement.
A line that starts with `@`, or with `.` and a name, continues the line before it, rather than starting a statement of its own; see [`lang.lexical`] for the newline rules.

## The script's value

A script's value is the value of its last statement, when that statement is an expression.
The values of earlier expressions are discarded:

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

Next, [Making decisions](frost:intro.decisions) puts these values to work choosing between them.
