# Globals

The functions every script may call without importing anything.

The globals are grouped by what they work on.

## Types and conversion

These functions test a value's type, write a value as text, and convert a value to another type.
Each function whose name begins with `is_` takes any value and returns a Bool.
Each returns `true` exactly when its type constraint matches in a pattern: `is_int(x)` is `true` when `x is Int` matches ([`lang.patterns`]).

### `is_null`

Tests whether a value is `null`.

```frost illustrative
is_null(value)
```

`false` is not `null`:

```frost
[is_null(null), is_null(false)]
#= {result: [true, false]}
```

### `is_int`

Tests whether a value is an Int.

```frost illustrative
is_int(value)
```

A Float with no fractional part, such as `3.0`, is not an Int:

```frost
[is_int(3), is_int(3.0)]
#= {result: [true, false]}
```

### `is_float`

Tests whether a value is a Float.

```frost illustrative
is_float(value)
```

An Int is not a Float:

```frost
[is_float(3.0), is_float(3)]
#= {result: [true, false]}
```

### `is_bool`

Tests whether a value is a Bool: `true` or `false`.

```frost illustrative
is_bool(value)
```

`null` is not a Bool:

```frost
[is_bool(false), is_bool(null)]
#= {result: [true, false]}
```

### `is_string`

Tests whether a value is a String.

```frost illustrative
is_string(value)
```

Bytes are not a String, even when they hold text:

```frost
[is_string('hi'), is_string(x'6869')]
#= {result: [true, false]}
```

### `is_bytes`

Tests whether a value is Bytes.

```frost illustrative
is_bytes(value)
```

A String is not Bytes:

```frost
[is_bytes(x'6869'), is_bytes('hi')]
#= {result: [true, false]}
```

### `is_array`

Tests whether a value is an Array.

```frost illustrative
is_array(value)
```

A Map is not an Array, even when its keys are Ints:

```frost
[is_array(['a']), is_array({[0]: 'a'})]
#= {result: [true, false]}
```

### `is_map`

Tests whether a value is a Map.

```frost illustrative
is_map(value)
```

```frost
[is_map({name: 'Ada'}), is_map([])]
#= {result: [true, false]}
```

### `is_function`

Tests whether a value is a function.

```frost illustrative
is_function(value)
```

A lambda and a global function are both functions; a String naming a function is not:

```frost
[is_function(fn x -> x), is_function(len), is_function('len')]
#= {result: [true, true, false]}
```

### `is_opaque`

Tests whether a value is an Opaque.

```frost illustrative
is_opaque(value)
```

An Opaque is a value made by the host or a native module, which a script can pass along but cannot look inside ([`lang.types`]).
[`std.math.special_float`] returns one:

```frost
def inf = import('std.math').special_float('inf')

[is_opaque(inf), is_opaque(1.5)]
#= {result: [true, false]}
```

### `is_nonnull`

Tests whether a value is anything but `null`.

```frost illustrative
is_nonnull(value)
```

It does not test truthiness ([`lang.expressions`]).
It is `true` for `0` and for `false`:

```frost
[is_nonnull(0), is_nonnull(false), is_nonnull(null)]
#= {result: [true, true, false]}
```

### `is_numeric`

Tests whether a value is a number: an Int or a Float.

```frost illustrative
is_numeric(value)
```

It is `false` for a String that holds a number:

```frost
[is_numeric(2), is_numeric(2.5), is_numeric('2')]
#= {result: [true, true, false]}
```

### `is_primitive`

Tests whether a value is Null, a Bool, an Int, a Float, a String, or Bytes.

```frost illustrative
is_primitive(value)
```

It is `false` for an Array, a Map, a function, and an Opaque:

```frost
def inf = import('std.math').special_float('inf')

[is_primitive('hi'), is_primitive([]), is_primitive({}), is_primitive(len), is_primitive(inf)]
#= {result: [true, false, false, false, false]}
```

### `is_structured`

Tests whether a value is an Array or a Map.

```frost illustrative
is_structured(value)
```

```frost
[is_structured([]), is_structured({}), is_structured('abc')]
#= {result: [true, true, false]}
```

### `is_flat`

Tests whether a value is a String or Bytes.

```frost illustrative
is_flat(value)
```

```frost
[is_flat('a'), is_flat(x'61'), is_flat(['a'])]
#= {result: [true, true, false]}
```

### `type`

Returns the name of a value's type.

```frost illustrative
type(value)
```

The name is one of `'Null'`, `'Bool'`, `'Int'`, `'Float'`, `'String'`, `'Bytes'`, `'Array'`, `'Map'`, `'Function'`, and `'Opaque'` ([`lang.types`]):

```frost
[type(42), type('42'), type([42]), type(len)]
#= {result: ['Int', 'String', 'Array', 'Function']}
```

It never returns the name of a type category, such as `'Numeric'` or `'Flat'`.
It returns `'Opaque'` for every Opaque; [`global@to_string`] shows which kind of Opaque a value is.

To test for one type, the `is_` functions, such as [`global@is_int`], read more clearly than comparing names: `is_int(x)` rather than `type(x) == 'Int'`.

### `to_string`

Returns a value's text form, as a String.

```frost illustrative
to_string(value)
```

`to_string` accepts any value and never raises an error.
It returns the same text that a format String's interpolation produces and that [`global@print`] prints.

A String is returned unchanged.
`null`, a Bool, an Int, and a Float are written as in Frost code, and a Float always has a decimal point or an exponent:

```frost
[to_string('hi'), to_string(null), to_string(42), to_string(2.0), to_string(1e16)]
#= {result: ['hi', 'null', '42', '2.0', '1e16']}
```

An Array or a Map is written on one line.
A String inside it is in double quotes, with any double quote, backslash, or control character escaped.
Each Map key is in brackets, and the entries are in key order ([`lang.types.collections`]):

```frost
to_string({tags: ['a', 'b'], name: 'Ada'})
#= {result: '{ ["name"]: "Ada", ["tags"]: [ "a", "b" ] }'}
```

Bytes are written as a Bytes literal, not decoded; [`global@from_utf8`] decodes them.
A function is written `<Function>`.
An Opaque is written in angle brackets with the name of its kind and, for some kinds, a detail such as `inf`:

```frost
def inf = import('std.math').special_float('inf')

[to_string(x'6869'), to_string(len), to_string(inf)]
#= {result: ["x'6869'", '<Function>', '<SpecialFloat: inf>']}
```

A very deeply nested or very large Array or Map is abbreviated in the text.

[`global@pretty`] writes an Array or a Map across lines instead, and [`global@debug_dump`] also quotes a String value.
To write a number with a fixed number of decimal places, use [`std.encoding.fmt_fixed`].
To write an Int in another base, use [`std.encoding.fmt_int`].

### `pretty`

Returns a value's text form, with Arrays and Maps laid out across lines.

```frost illustrative
pretty(value)
```

Each Array element or Map entry has its own line, indented by four spaces for each level of nesting.
Unlike [`global@to_string`], `pretty` writes a Map key bare where it could be written bare in a Map literal, such as `name`; other keys are in brackets:

```frost
pretty({name: 'Ada', langs: ['en'], ['full name']: 'Ada Lovelace'})
#= {result: '{\n    ["full name"]: "Ada Lovelace",\n    langs: [\n        "en"\n    ],\n    name: "Ada"\n}'}
```

Printed, that result reads:

```text
{
    ["full name"]: "Ada Lovelace",
    langs: [
        "en"
    ],
    name: "Ada"
}
```

The result has no final newline.
Any other value, and an empty Array or Map, is written as [`global@to_string`] writes it.
Like `to_string`, `pretty` abbreviates a very deeply nested or very large Array or Map.
`pretty` accepts any value and never raises an error.

### `to_int`

Converts a number, or a String holding a whole number, to an Int.

```frost illustrative
to_int(value)
```

An Int is returned unchanged.
A Float drops its fractional part, rounding toward zero:

```frost
[to_int(7), to_int(2.7), to_int(-2.7)]
#= {result: [7, 2, -2]}
```

A String is read as a whole number in decimal: digits, with an optional `-` or `+` in front.
A String holding any other character, such as a space or a decimal point, gives `null`, and so does an empty String:

```frost
[to_int('42'), to_int('-42'), to_int(' 42'), to_int('4.2'), to_int('')]
#= {result: [42, -42, null, null, null]}
```

A Float or a String whose number is beyond the range of an Int also gives `null` (see [`lang.types.numbers`] for the range).

Raises an error if `value` is not an Int, a Float, or a String.

To round a Float another way, use [`std.math.round`], [`std.math.floor`], or [`std.math.ceil`].
To read a whole number in another base, use [`std.encoding.parse_int`].

### `to_float`

Converts a number, or a String holding a number, to a Float.

```frost illustrative
to_float(value)
```

A Float is returned unchanged.
An Int becomes the nearest Float.
Beyond 2^53 in either direction, not every Int has an exact Float, so a large Int may change slightly:

```frost
def big = 9007199254740993  # 2^53 + 1

[to_float(3), to_float(big)]
#= {result: [3.0, 9007199254740992.0]}
```

A String is read as a decimal number, with an optional sign, decimal point, and exponent.
Any other String, such as one with a space, gives `null`:

```frost
[to_float('1.5'), to_float('3'), to_float('-2e3'), to_float(' 1.5'), to_float('abc')]
#= {result: [1.5, 3.0, -2000.0, null, null]}
```

Because a Float is always finite ([`lang.types.numbers`]), `'inf'`, `'nan'`, and a number too large for a Float, such as `'1e400'`, give `null`.

Raises an error if `value` is not an Int, a Float, or a String.

### `to_bytes`

Encodes a String as UTF-8, returning Bytes.

```frost illustrative
to_bytes(text)
```

`text` may also be Bytes, which are returned unchanged, even when they are not valid UTF-8:

```frost
[to_bytes('h\u{e9}'), to_bytes(x'ff')]
#= {result: [x'68c3a9', x'ff']}
```

Raises an error if `text` is neither a String nor Bytes.

[`global@from_utf8`] decodes the Bytes back to a String.
[`std.encoding.to_ints`] lists the octets as Ints.
See [`lang.types.text`] for Strings and Bytes.

### `from_utf8`

Decodes UTF-8 Bytes into a String.

```frost illustrative
from_utf8(bytes)
```

Returns the decoded String, or `null` if `bytes` is not valid UTF-8; there is no partial result:

```frost
[from_utf8(x'68c3a9'), from_utf8(x'ff'), from_utf8(x'68ff')]
#= {result: ['h\u{e9}', null, null]}
```

Raises an error if `bytes` is not Bytes.
A String is not accepted.

[`global@to_bytes`] encodes a String as UTF-8.
[`std.encoding.from_ints`] makes Bytes from an Array of Ints.
See [`lang.types.text`] for Strings and Bytes.

## Text

These functions split, join, search, and tidy up Strings.
Many also work on Bytes, and on a mix of Strings and Bytes, where each String counts as its UTF-8 octets ([`lang.types.text`]).

### `split`

Splits a String at each occurrence of a separator.

```frost illustrative
split(text, separator)
```

Returns an Array of the pieces between the occurrences of `separator`, in order.
The separators themselves are not in the result.
If `separator` does not occur, the Array holds one piece: all of `text`.

```frost
'red,green,blue' @ split(',')
#= {result: ['red', 'green', 'blue']}
```

Every occurrence splits, so a separator at either end, or two in a row, gives an empty String:

```frost
',a,,b,' @ split(',')
#= {result: ['', 'a', '', 'b', '']}
```

Occurrences are found from left to right and do not overlap:

```frost
'aaa' @ split('aa')
#= {result: ['', 'a']}
```

An empty `separator` splits `text` into its characters, as [`global@len`] counts them:

```frost
'abc' @ split('')
#= {result: ['a', 'b', 'c']}
```

An empty `text` gives `['']`, or `[]` when `separator` is empty too.
`text` and `separator` may each be a String or Bytes.
If either is Bytes, the pieces are Bytes, and an empty `separator` splits into single octets.
Raises an error if `text` or `separator` is neither a String nor Bytes.

[`global@join`] with the same separator puts the pieces back together.
[`global@split_once`] splits at the first occurrence only, [`global@lines`] splits text into lines, and [`std.regex.split`] splits at the matches of a regular expression.

### `split_once`

Splits a String in two at the first occurrence of a separator.

```frost illustrative
split_once(text, separator)
```

Returns a two-element Array: the part of `text` before the first occurrence of `separator`, and everything after it.
Returns `null` if `separator` does not occur.

```frost
'key=a=b' @ split_once('=')
#= {result: ['key', 'a=b']}
```

```frost
'verbose' @ split_once('=')
#= {result: null}
```

An empty `separator` occurs only between two characters, as in [`global@split`].
So it splits off the first character, and a String of fewer than two characters gives `null`:

```frost
['abc' @ split_once(''), 'a' @ split_once('')]
#= {result: [['a', 'bc'], null]}
```

`text` and `separator` may each be a String or Bytes.
If either is Bytes, both parts are Bytes, and an empty `separator` splits off the first octet.
Raises an error if `text` or `separator` is neither a String nor Bytes.

To split at every occurrence, use [`global@split`].

### `lines`

Splits a String into its lines.

```frost illustrative
lines(text)
```

A line ends at a newline (`\n`) or at a carriage return and newline (`\r\n`).
The line endings are not part of the lines.
A line ending at the very end of `text` does not add an empty line.

```frost
'one\ntwo\r\nthree\n' @ lines()
#= {result: ['one', 'two', 'three']}
```

A blank line gives an empty String.
A carriage return alone does not end a line.
An empty String gives `[]`, since it has no lines.
Raises an error if `text` is not a String.

### `join`

Joins an Array of Strings into one String, with a separator between neighboring elements.

```frost illustrative
join(pieces, separator)
```

An Array of one element gets no separator, and an empty Array gives an empty String.

```frost
['red', 'green', 'blue'] @ join(', ')
#= {result: 'red, green, blue'}
```

The elements and `separator` may each be a String or Bytes.
If `separator` or any element is Bytes, the result is Bytes, even for an empty Array.
Raises an error if `pieces` is not an Array, or if `separator` or any element is neither a String nor Bytes.
To join other values, convert them first, for example with [`global@to_string`]:

```frost
[2026, 11, 27] @ map(to_string) @ join('-')
#= {result: '2026-11-27'}
```

[`global@split`] does the reverse.

### `replace`

Replaces every occurrence of a substring in a String.

```frost illustrative
replace(text, substring, replacement)
```

Returns `text` with each occurrence of `substring` replaced by `replacement`.

```frost
'2026-11-27' @ replace('-', '/')
#= {result: '2026/11/27'}
```

If `substring` does not occur, or is empty, nothing is replaced.
Occurrences are found from left to right and do not overlap, and the inserted text is never searched again:

```frost
['aaa' @ replace('aa', 'b'), 'a' @ replace('a', 'aa')]
#= {result: ['ba', 'aa']}
```

`text`, `substring`, and `replacement` may each be a String or Bytes; if any of them is Bytes, the result is Bytes.
Raises an error if any of the three is neither a String nor Bytes.

To replace the matches of a regular expression, use [`std.regex.replace`].

### `trim`

Removes whitespace from both ends of a String.

```frost illustrative
trim(text)
```

Whitespace is spaces, tabs, line breaks, and the other characters that [`std.string.is_whitespace`] accepts.
Whitespace between other characters is kept.

```frost
'  two words \n' @ trim()
#= {result: 'two words'}
```

Raises an error if `text` is not a String.
[`global@trim_left`] and [`global@trim_right`] trim one end only.

### `trim_left`

Removes whitespace from the start of a String.

```frost illustrative
trim_left(text)
```

```frost
'  indented line  ' @ trim_left()
#= {result: 'indented line  '}
```

Whitespace means the same as for [`global@trim`].
The start is where the text begins, even for text written right to left.
Raises an error if `text` is not a String.

### `trim_right`

Removes whitespace from the end of a String.

```frost illustrative
trim_right(text)
```

```frost
'last line\r\n' @ trim_right()
#= {result: 'last line'}
```

Whitespace means the same as for [`global@trim`].
The end is where the text ends, even for text written right to left.
Raises an error if `text` is not a String.

### `to_upper`

Converts a String to uppercase.

```frost illustrative
to_upper(text)
```

```frost
'Hello, World!' @ to_upper()
#= {result: 'HELLO, WORLD!'}
```

Characters without case, such as digits and punctuation, are unchanged.
Conversion follows Unicode's rules, so one character can become several, such as the German sharp s:

```frost
'stra\u{df}e' @ to_upper()
#= {result: 'STRASSE'}
```

Raises an error if `text` is not a String.
To test whether a String is uppercase, use [`std.string.is_uppercase`].

### `to_lower`

Converts a String to lowercase.

```frost illustrative
to_lower(text)
```

```frost
'Hello, World!' @ to_lower()
#= {result: 'hello, world!'}
```

Characters without case are unchanged, and conversion follows Unicode's rules, as for [`global@to_upper`].
Raises an error if `text` is not a String.
To test whether a String is lowercase, use [`std.string.is_lowercase`].

### `starts_with`

Tests whether a String starts with a prefix.

```frost illustrative
starts_with(text, prefix)
```

Returns `true` if `text` starts with `prefix`, and `false` otherwise.

```frost
'report.csv' @ starts_with('report')
#= {result: true}
```

Case matters, and every String starts with the empty String.
`text` and `prefix` may each be a String or Bytes.
Raises an error if `text` or `prefix` is neither a String nor Bytes.

[`global@ends_with`] tests the other end, [`global@contains`] tests anywhere, and [`std.string.strip_prefix`] removes a prefix.

### `ends_with`

Tests whether a String ends with a suffix.

```frost illustrative
ends_with(text, suffix)
```

Returns `true` if `text` ends with `suffix`, and `false` otherwise.

```frost
'report.csv' @ ends_with('.csv')
#= {result: true}
```

Case matters, and every String ends with the empty String.
`text` and `suffix` may each be a String or Bytes.
Raises an error if `text` or `suffix` is neither a String nor Bytes.

[`global@starts_with`] tests the other end, [`global@contains`] tests anywhere, and [`std.string.strip_suffix`] removes a suffix.

## Operators as functions

Each binary operator except `and` and `or` has a function here that gives the same result, for places where a function is needed, such as an argument to [`global@reduce`] or [`global@zip_with`].
[`lang.operators`] describes the operators themselves.

### `plus`

Adds two numbers, joins two Strings, Bytes, or Arrays, or merges two Maps, as `left + right` does.

```frost illustrative
plus(left, right)
```

Two Ints give an Int; with a Float on either side, the result is a Float.
Two Strings, two Bytes, or two Arrays are joined, `left` first.
Two Maps are merged, and where both have the same key, the value from `right` wins.
The merge is shallow: a nested Map from `right` replaces the one from `left` whole.
[`global@deep_merge`] merges nested Maps.

It raises an error for any other pair of types, such as a String and an Int, or a String and a Bytes value.
It also raises an error if an Int result overflows, or if a Float result is too large to be finite.
[`std.bits.wrapping_add`] wraps around on overflow instead.
[`lang.operators`] gives the full rules.

With [`global@reduce`], `plus` merges several Maps in order, so a later value wins:

```frost
def defaults = {color: 'blue', size: 10}
def overrides = [{size: 12}, {color: 'red'}]

overrides @ reduce(defaults, plus)
#= {result: {color: 'red', size: 12}}
```

### `minus`

Subtracts `right` from `left`, as `left - right` does.

```frost illustrative
minus(left, right)
```

Two Ints give an Int; with a Float on either side, the result is a Float.
Raises an error if either argument is not a number, if an Int result overflows, or if a Float result is too large to be finite.
[`std.bits.wrapping_sub`] wraps around on overflow instead.

```frost
def budget = 100
def expenses = [30, 25, 10]

expenses @ reduce(budget, minus)
#= {result: 35}
```

### `times`

Multiplies `left` by `right`, as `left * right` does.

```frost illustrative
times(left, right)
```

Two Ints give an Int; with a Float on either side, the result is a Float.
Raises an error if either argument is not a number, if an Int result overflows, or if a Float result is too large to be finite.
[`std.bits.wrapping_mul`] wraps around on overflow instead.

```frost
def prices = [3, 10, 4]
def counts = [2, 1, 5]

zip_with(times, prices, counts)
#= {result: [6, 10, 20]}
```

### `divide`

Divides `left` by `right`, as `left / right` does.

```frost illustrative
divide(left, right)
```

Two Ints give an Int, rounded toward zero; with a Float on either side, the result is a Float.
Raises an error if either argument is not a number, or if `right` is zero.
It also raises an error if an Int result overflows (only the least Int, `-9223372036854775808`, divided by `-1` does), or if a Float result is too large to be finite.

```frost
[divide(7, 2), divide(-7, 2), divide(7.0, 2)]
#= {result: [3, -3, 3.5]}
```

### `mod`

Returns the remainder of dividing `left` by `right`, as `left % right` does.

```frost illustrative
mod(left, right)
```

The remainder has the sign of `left`, since Int division rounds toward zero.
Raises an error if either argument is not an Int, or if `right` is zero.

```frost
[mod(7, 3), mod(-7, 3)]
#= {result: [1, -1]}
```

### `equal`

Tests whether `left` and `right` are equal, as `left == right` does.

```frost illustrative
equal(left, right)
```

It accepts any two values and never raises an error.
Values of different types are never equal, so an Int never equals a Float.
[`lang.operators`] says when two values of the same type are equal.

```frost
[equal([1, 2], [1, 2]), equal(1, 1.0)]
#= {result: [true, false]}
```

### `not_equal`

Tests whether `left` and `right` are not equal, as `left != right` does.

```frost illustrative
not_equal(left, right)
```

It always returns the opposite of [`global@equal`], and never raises an error.

```frost
def expected = ['a', 'b', 'c']
def actual = ['a', 'x', 'c']

zip_with(not_equal, expected, actual)
#= {result: [false, true, false]}
```

### `less_than`

Tests whether `left` is less than `right`, as `left < right` does.

```frost illustrative
less_than(left, right)
```

It compares two numbers, two Strings, two Bytes, or two Arrays.
An Int and a Float compare by value.
Two Arrays compare element by element, and the first pair of elements that do not order as equal decides the result.
It raises an error for any other pair, such as two Maps, a String and an Int, or a String and a Bytes value.
It also raises an error if the deciding pair of elements of two Arrays has no order, such as two Maps.
[`lang.operators`] gives the full rules.

```frost
[less_than(2, 2.5), less_than('b', 'a')]
#= {result: [true, false]}
```

### `less_than_or_equal`

Tests whether `left` is less than or equal to `right`, as `left <= right` does.

```frost illustrative
less_than_or_equal(left, right)
```

It raises an error for the same pairs as [`global@less_than`].
Ordering compares an Int and a Float by value, but values of different types are never equal.
So `less_than_or_equal(1, 1.0)` is true even though `equal(1, 1.0)` is false:

```frost
[less_than_or_equal(1, 1.0), equal(1, 1.0)]
#= {result: [true, false]}
```

### `greater_than`

Tests whether `left` is greater than `right`, as `left > right` does.

```frost illustrative
greater_than(left, right)
```

It raises an error for the same pairs as [`global@less_than`].
With `greater_than` as its comparator in place of `<`, [`global@sorted`] puts the largest element first:

```frost
[3, 1, 2] @ sorted(greater_than)
#= {result: [3, 2, 1]}
```

### `greater_than_or_equal`

Tests whether `left` is greater than or equal to `right`, as `left >= right` does.

```frost illustrative
greater_than_or_equal(left, right)
```

It raises an error for the same pairs as [`global@less_than`].

```frost
def scores = [72, 45, 90]
def passing = [50, 50, 80]

zip_with(greater_than_or_equal, scores, passing)
#= {result: [true, false, true]}
```

## Reading and updating collections

These functions read the keys, values, and elements of Maps and Arrays, and make updated copies of them.
A collection never changes ([`lang.overview`]): a function that updates one returns a new collection and leaves the original as it was.

### `keys`

Returns a Map's keys as an Array.

```frost illustrative
keys(map)
```

The keys come sorted, in key order ([`lang.types.collections`]), which is also the order [`global@values`] uses.
Raises an error if `map` is not a Map.

```frost
{name: 'Ada', age: 36} @ keys()
#= {result: ['age', 'name']}
```

### `values`

Returns a Map's values as an Array.

```frost illustrative
values(map)
```

The values come in the order of their keys ([`lang.types.collections`]): `values(map)[i]` is the value for the key `keys(map)[i]`.
Raises an error if `map` is not a Map.

```frost
{name: 'Ada', age: 36} @ values()
#= {result: [36, 'Ada']}
```

### `map_keys`

Returns a copy of a Map with each key replaced by the result of a function.

```frost illustrative
map_keys(map, function)
```

`function` is called once for each key, in key order, with the key as its only argument.
The values are unchanged.

```frost
{apples: 3, pears: 5} @ map_keys(to_upper)
#= {result: {APPLES: 3, PEARS: 5}}
```

When `function` returns the same new key for two keys, the result has one entry for it.
Its value comes from the later of the two keys in key order:

```frost
{apple: 1, avocado: 2, banana: 3} @ map_keys(fn name -> slice(name, 0, 1))
#= {result: {a: 2, b: 3}}
```

Raises an error if `map` is not a Map, or if `function` returns anything other than a Bool, Int, Float, String, or Bytes, the types a Map key can have ([`lang.types.collections`]).
To change values as well as keys, use [`global@map`], whose function receives both.

### `map_values`

Returns a copy of a Map with each value replaced by the result of a function.

```frost illustrative
map_values(map, function)
```

`function` is called once for each entry, in key order, with the entry's value as its only argument.
The keys are unchanged.
To use the key too, use [`global@map`], whose function receives both.
Raises an error if `map` is not a Map.

```frost
{apples: 3, pears: 5} @ map_values($($ * 2))
#= {result: {apples: 6, pears: 10}}
```

### `len`

Returns the length of a String, Bytes, Array, or Map.

```frost illustrative
len(value)
```

The length of a String is its number of characters ([`lang.types.text`]), and of Bytes its number of octets (bytes).
The length of an Array is its number of elements, and of a Map its number of entries.
Only the top level counts: a nested collection is one element or one value.
Any other type of value raises an error.

```frost
[len('h\u{e9}llo'), len(x'00ff'), len([1, [2, 3]]), len({a: 1, b: 2})]
#= {result: [5, 2, 2, 2]}
```

### `has`

Tests whether a Map has an entry with a key, or an Array has an element at an index.

```frost illustrative
has(map, key)
has(array, index)
```

For a Map, the result is `true` if the Map has an entry with `key`, even one whose value is `null`.
Unlike indexing, `has` distinguishes a missing entry from one holding `null`:

```frost
def user = {name: 'Ada', email: null}
[user @ has('email'), user @ has('phone'), user['email'], user['phone']]
#= {result: [true, false, null, null]}
```

Keys of different types are different keys, so `has({[1]: 'x'}, 1.0)` is `false` ([`lang.types.collections`]).

For an Array, the result is `true` if `index` is in range.
A negative index counts back from the end, as in indexing:

```frost
def scores = [10, 20, 30]
[scores @ has(2), scores @ has(3), scores @ has(-3)]
#= {result: [true, false, true]}
```

Raises an error if the first argument is not a Map or an Array, if `key` is not a Bool, Int, Float, String, or Bytes, or if `index` is not an Int.
To look for a value in an Array, use [`global@contains`].

### `contains`

Tests whether an Array holds a given value, or a String or Bytes holds a substring.

```frost illustrative
contains(array, value)
contains(text, substring)
```

For an Array, the result is `true` if any element equals `value` by `==` ([`lang.operators`]), so `1.0` does not match `1`.
`value` is compared with each whole element, so a nested Array can be found, but not a run of elements:

```frost
def pairs = [[1, 2], [3, 4]]
[pairs @ contains([3, 4]), [1, 2, 3] @ contains([1, 2]), [1, 2] @ contains(1.0)]
#= {result: [true, false, false]}
```

For a String or Bytes, the result is `true` if `substring` appears anywhere in `text`.
Case matters, and an empty `substring` appears in every text.
`text` and `substring` may each be a String or Bytes; if either is Bytes, a String counts as its UTF-8 octets ([`lang.types.text`]).

```frost
['apple pie' @ contains('pie'), 'apple pie' @ contains('Pie')]
#= {result: [true, false]}
```

Raises an error if the first argument is not an Array, a String, or Bytes, or if `text` is searched for something other than a String or Bytes.
To look for a key in a Map, use [`global@has`].
To find where a substring starts in a String, use [`std.string.index_of`]; to test only the start or the end, use [`global@starts_with`] or [`global@ends_with`].

### `index`

Makes a function that reads one key or index from a collection.

```frost illustrative
index(key)
```

The function takes one argument, a collection, and returns `collection[key]`.
It reads exactly as indexing does ([`lang.types.collections`]): a missing key or an index out of range gives `null`, and a negative index counts back from the end.
Raises an error wherever indexing would.

Use `index` where a function is expected, such as the argument to [`global@map`]; `index('name')` is short for `$($['name'])`:

```frost
def people = [{name: 'Ada'}, {name: 'Alan'}, {}]
people @ map(index('name'))
#= {result: ['Ada', 'Alan', null]}
```

`index` does not search for anything; to find the position of an element, use [`global@find_index`].

### `dig`

Reads the value at a path of keys and indexes, or returns `null` if a step is missing.

```
dig(collection, ...keys)
```

Starting from `collection`, each key in turn indexes the value found so far, as `value[key]` does ([`lang.types.collections`]).
Keys may mix Map keys and Array indexes.
If `collection` is `null`, or any step gives `null` (a missing key, an index out of range, or a stored `null`), `dig` stops and returns `null`.
With no keys, it returns `collection`.

```frost
def order = {items: [{name: 'tea', qty: 2}]}
[order @ dig('items', 0, 'name'), order @ dig('items', 5, 'name'), order @ dig('customer', 'email')]
#= {result: ['tea', null, null]}
```

The value at the end of the path may be of any type.
But if keys remain and the value found so far is not a Map, an Array, or `null` (such as a String or `false`), `dig` raises an error, as indexing does.
Here `qty` holds an Int, which cannot be indexed:

```frost
{qty: 2} @ dig('qty', 'unit')
#= {raises: 'Cannot index'}
```

Each key is a separate argument.
To follow a path held in an Array, use [`global@call`], which passes an Array's elements as separate arguments:

```frost
def order = {items: [{qty: 2}]}
def path = ['items', 0, 'qty']

call(dig, [order] + path)
#= {result: 2}
```

### `dig_set`

Returns a copy of a collection with the value at a path of keys and indexes replaced.

```
dig_set(collection, value, ...keys)
```

Each key indexes the value found so far, as in [`global@dig`], and the value at the end of the path becomes `value`.
The result is a new collection with that one change; `collection` itself is unchanged.

```frost
def config = {server: {host: 'localhost', port: 80}}
config @ dig_set(8080, 'server', 'port')
#= {result: {server: {host: 'localhost', port: 8080}}}
```

The last key may be new to its Map, which adds an entry:

```frost
def config = {server: {port: 80}}
config @ dig_set(true, 'server', 'tls')
#= {result: {server: {port: 80, tls: true}}}
```

Unlike `dig`, `dig_set` does not stop at a missing step.
Each step must find a Map or an Array to index, and `dig_set` never creates one, so a missing key or a `null` before the last key raises an error.
An Array is never resized: its index must be an Int in range, and a negative index counts back from the end.
A Map's key must be a Bool, Int, Float, String, or Bytes.
With no keys, the result is `value` itself.

Here `config` has no `proxy`, so there is no Map to add `port` to, and `dig_set` raises an error:

```frost
def config = {server: {}}
config @ dig_set(443, 'proxy', 'port')
#= {raises: 'no value'}
```

### `dig_update`

Returns a copy of a collection with the value at a path of keys and indexes replaced by the result of a function.

```
dig_update(collection, function, ...keys)
```

`dig_update` follows the path as [`global@dig_set`] does, with the same rules and errors.
It calls `function` once with the value at the end of the path, and puts the result in its place:

```frost
def stock = {fruit: {apples: 3}}
stock @ dig_update($($ + 1), 'fruit', 'apples')
#= {result: {fruit: {apples: 4}}}
```

Where the last key is new to its Map, `function` receives `null`:

```frost
def stock = {fruit: {apples: 3}}
stock @ dig_update(fn count -> (count or 0) + 1, 'fruit', 'pears')
#= {result: {fruit: {apples: 3, pears: 1}}}
```

With no keys, `function` receives `collection` itself.
`function` is called only after the whole path is found, so a bad path raises an error before it runs.

### `to_entries`

Returns a Map's entries as an Array of Maps, each with a `key` and a `value`.

```frost illustrative
to_entries(map)
```

The entries come in key order ([`lang.types.collections`]).
[`global@from_entries`] turns such an Array back into a Map.
Raises an error if `map` is not a Map.

```frost
{tea: 3, jam: 4} @ to_entries()
#= {result: [{key: 'jam', value: 4}, {key: 'tea', value: 3}]}
```

### `from_entries`

Builds a Map from an Array of Maps, each with a `key` and a `value`.

```frost illustrative
from_entries(entries)
```

Each element adds one entry to the result, from its `key` and its `value`; the element's other keys are ignored.
A `value` of `null` is kept.
When two elements have the same key, the later one wins.
An empty Array gives an empty Map.

```frost
from_entries([{key: 'tea', value: 3}, {key: 'jam', value: 4}, {key: 'tea', value: 5}])
#= {result: {jam: 4, tea: 5}}
```

Raises an error if `entries` is not an Array, if an element is not a Map or has no `key` or no `value`, or if a `key` is not a Bool, Int, Float, String, or Bytes.

### `dissoc`

Returns a copy of a Map without the entries for the given keys.

```
dissoc(map, ...keys)
```

The name is short for "dissociate".
A key the Map does not have is ignored:

```frost
def user = {name: 'Ada', password: 'secret', email: 'ada@example.com'}
user @ dissoc('password', 'phone')
#= {result: {name: 'Ada', email: 'ada@example.com'}}
```

Keys of different types are different keys, so removing `1` leaves an entry with the key `'1'` ([`lang.types.collections`]).
Raises an error if `map` is not a Map, or if a key is not a Bool, Int, Float, String, or Bytes.

### `deep_merge`

Merges two Maps, merging the Maps nested inside them too.

```frost illustrative
deep_merge(left, right)
```

`deep_merge` works like `left + right` ([`lang.operators`]): the result has the entries of both, and where both have a key, the value from `right` wins.
The exception is a key where both values are Maps.
Those two Maps are merged by the same rule, at any depth.
Every other value from `right` replaces the one in `left`; Arrays are replaced, never joined.

```frost
def defaults = {server: {host: 'localhost', port: 80}, tags: ['web']}
def settings = {server: {port: 8080}, tags: ['api']}
[defaults + settings, defaults @ deep_merge(settings)]
#= {result: [
#=     {server: {port: 8080}, tags: ['api']},
#=     {server: {host: 'localhost', port: 8080}, tags: ['api']},
#= ]}
```

Raises an error if either argument is not a Map.

### `map_into`

Calls a function on each element of an Array and merges the Maps it returns into one.

```frost illustrative
map_into(array, function)
```

`function` is called once for each element of `array`, in order, and must return a Map.
The Maps are merged in order, as by `+` ([`lang.operators`]): a later entry replaces an earlier one with the same key.
An empty Array gives an empty Map.

```frost
['tea', 'cake'] @ map_into(fn word -> {[word]: len(word)})
#= {result: {tea: 3, cake: 4}}
```

Returning an empty Map adds nothing, so `map_into` can skip elements:

```frost
[3, -1, 4] @ map_into(fn n -> if n > 0: {[n]: n * n} else: {})
#= {result: {[3]: 9, [4]: 16}}
```

Raises an error if `array` is not an Array, or if `function` returns anything other than a Map.

## Building and slicing Arrays

These functions make new Arrays, and take parts of Arrays, Strings, and Bytes.
Several take a *sequence*: a String, Bytes, or an Array.
A String's elements are its characters, and the elements of Bytes are its octets.

### `range`

Makes an Array of Ints counting from a start toward a stop.

```frost illustrative
range(stop)
range(start, stop)
range(start, stop, step)
```

The count begins at `start`, which defaults to `0`, and moves by `step`, which defaults to `1`.
A negative `step` counts down.
The count stops before `stop`, so `stop` itself is never included.

All three arguments are Ints.
Raises an error if `step` is `0`.
Counting near the largest or smallest Int never raises an overflow error.

```frost
[range(5), range(2, 5)]
#= {result: [[0, 1, 2, 3, 4], [2, 3, 4]]}
```

A step skips values, and a negative step counts down:

```frost
[range(0, 10, 3), range(5, 0, -1)]
#= {result: [[0, 3, 6, 9], [5, 4, 3, 2, 1]]}
```

When `start` is already at `stop`, or beyond it in the direction `step` moves, the range is empty:

```frost
[range(5, 5), range(5, 2), range(0, 5, -1)]
#= {result: [[], [], []]}
```

### `nulls`

Makes an Array of `count` nulls.

```frost illustrative
nulls(count)
```

`nulls(count)` is the same as `repeat(null, count)` ([`global@repeat`]).
Raises an error if `count` is negative.

```frost
nulls(3)
#= {result: [null, null, null]}
```

### `repeat`

Makes an Array holding `count` copies of a value.

```frost illustrative
repeat(value, count)
```

`value` may be anything.
A String or an Array is one element of the result, not spliced in; to join copies of a sequence together, use [`global@tile`].
Raises an error if `count` is negative.

```frost
[repeat(0, 3), repeat([1, 2], 2)]
#= {result: [[0, 0, 0], [[1, 2], [1, 2]]]}
```

### `tile`

Joins `count` copies of a sequence into one sequence of the same type.

```frost illustrative
tile(sequence, count)
```

`sequence` is a String, Bytes, or an Array.
A `count` of `0` gives an empty sequence.
Raises an error if `count` is negative.

```frost
['-' @ tile(5), [0, 1] @ tile(2)]
#= {result: ['-----', [0, 1, 0, 1]]}
```

[`global@repeat`] keeps the copies apart, as elements of an Array:

```frost
[tile('ab', 3), repeat('ab', 3)]
#= {result: ['ababab', ['ab', 'ab', 'ab']]}
```

### `slice`

Takes the elements of a sequence from one index up to another.

```frost illustrative
slice(sequence, start)
slice(sequence, start, end)
```

`sequence` is a String, Bytes, or an Array, and the result has the same type.
It holds the elements from index `start` up to, but not including, index `end`.
Without `end`, it holds every element from `start` on.

```frost
def digits = [1, 2, 3, 4, 5]

[digits @ slice(1, 3), digits @ slice(2)]
#= {result: [[2, 3], [3, 4, 5]]}
```

A negative index counts back from the end, as in indexing ([`lang.types.collections`]):

```frost
[[1, 2, 3, 4, 5] @ slice(1, -1), 'hello' @ slice(-3)]
#= {result: [[2, 3, 4], 'llo']}
```

An index past either end counts as that end, so any Int is accepted.
When `end` falls at or before `start` in the sequence, the slice is empty:

```frost
def letters = ['a', 'b', 'c']

[letters @ slice(0, 100), letters @ slice(-100), letters @ slice(2, 1)]
#= {result: [['a', 'b', 'c'], ['a', 'b', 'c'], []]}
```

`slice(sequence, -count)` does not take the last `count` elements when `count` is `0`: `-0` is `0`, so it returns the whole sequence.
Use [`global@tail`] instead.

### `stride`

Takes the elements of a sequence at indexes `0`, `step`, `2 * step`, and so on.

```frost illustrative
stride(sequence, step)
```

`sequence` is a String, Bytes, or an Array, and the result has the same type.
Raises an error if `step` is less than `1`.

```frost
[[1, 2, 3, 4, 5, 6] @ stride(2), 'abcdef' @ stride(3)]
#= {result: [[1, 3, 5], 'ad']}
```

### `take`

Takes the first `count` elements of a sequence.

```frost illustrative
take(sequence, count)
```

`sequence` is a String, Bytes, or an Array, and the result has the same type.
A `count` past the length gives the whole sequence.
Raises an error if `count` is negative.

```frost
[[1, 2, 3] @ take(2), [1, 2, 3] @ take(5), 'frost' @ take(2)]
#= {result: [[1, 2], [1, 2, 3], 'fr']}
```

### `drop`

Drops the first `count` elements of a sequence and returns the rest.

```frost illustrative
drop(sequence, count)
```

`sequence` is a String, Bytes, or an Array, and the result has the same type.
A `count` past the length gives an empty sequence.
Raises an error if `count` is negative.

```frost
[[1, 2, 3] @ drop(2), [1, 2, 3] @ drop(5), 'frost' @ drop(2)]
#= {result: [[3], [], 'ost']}
```

[`global@take`] and `drop` with the same count split a sequence in two:

```frost
def word = 'stream'

[take(word, 3), drop(word, 3)]
#= {result: ['str', 'eam']}
```

### `tail`

Takes the last `count` elements of a sequence.

```frost illustrative
tail(sequence, count)
```

`sequence` is a String, Bytes, or an Array, and the result has the same type.
A `count` past the length gives the whole sequence, and a `count` of `0` gives an empty one.
Raises an error if `count` is negative.

```frost
[[1, 2, 3] @ tail(2), [1, 2, 3] @ tail(0), 'frost' @ tail(3)]
#= {result: [[2, 3], [], 'ost']}
```

### `drop_tail`

Drops the last `count` elements of a sequence and returns the rest.

```frost illustrative
drop_tail(sequence, count)
```

`sequence` is a String, Bytes, or an Array, and the result has the same type.
A `count` past the length gives an empty sequence.
Raises an error if `count` is negative.

```frost
[[1, 2, 3] @ drop_tail(2), 'frost' @ drop_tail(3)]
#= {result: [[1], 'fr']}
```

[`global@tail`] returns the elements this drops.

### `slide`

Makes an Array of every window of `size` consecutive elements of an Array, in order.

```frost illustrative
slide(array, size)
```

Each window is an Array, and starts one element after the one before it, so the windows overlap.
An Array shorter than `size` gives an empty Array.
Raises an error if `size` is less than `1`.

```frost
[1, 2, 3, 4] @ slide(3)
#= {result: [[1, 2, 3], [2, 3, 4]]}
```

A window of two holds an element and the one after it.
Here, windows of two give the change from each reading to the next:

```frost
def readings = [3, 5, 4, 8]

readings @ slide(2) @ map($($[1] - $[0]))
#= {result: [2, -1, 4]}
```

To split an Array into pieces that do not overlap, use [`global@chunk`].

### `chunk`

Splits an Array into consecutive Arrays of `size` elements.

```frost illustrative
chunk(array, size)
```

The last chunk is shorter when the length is not a multiple of `size`.
An empty Array gives an empty Array.
Raises an error if `size` is less than `1`.

```frost
[1, 2, 3, 4, 5] @ chunk(2)
#= {result: [[1, 2], [3, 4], [5]]}
```

To split where the elements change rather than by count, use [`global@chunk_by`].

### `reverse`

Reverses the order of a sequence's elements.

```frost illustrative
reverse(sequence)
```

`sequence` is a String, Bytes, or an Array, and the result has the same type.
Only the outer Array is reversed, not any Array inside it.

```frost
[reverse([1, [2, 3]]), reverse('stop')]
#= {result: [[[2, 3], 1], 'pots']}
```

### `take_while`

Takes the elements at the start of an Array for which a predicate returns a truthy value.

```frost illustrative
take_while(array, predicate)
```

`predicate` is called with each element in turn, from the first, and the result ends just before the first element for which it returns a falsy value ([truthiness](frost:lang.expressions)).
`predicate` is not called on the elements after that one.

```frost
[1, 2, 3, 1] @ take_while($($ < 3))
#= {result: [1, 2]}
```

[`global@drop_while`] returns the rest.
[`global@filter`] keeps every element for which a predicate returns a truthy value, not only those at the start.

### `drop_while`

Drops the elements at the start of an Array for which a predicate returns a truthy value, and returns the rest.

```frost illustrative
drop_while(array, predicate)
```

`predicate` is called with each element in turn, from the first, and the result begins with the first element for which it returns a falsy value ([truthiness](frost:lang.expressions)).
`predicate` is not called on the elements after that one.

```frost
[1, 2, 3, 1] @ drop_while($($ < 3))
#= {result: [3, 1]}
```

[`global@take_while`] returns the elements this drops.

### `chunk_by`

Splits an Array into runs, starting a new run wherever a predicate returns a falsy value for an element and the one before it.

```frost illustrative
chunk_by(array, predicate)
```

`predicate` is called once for each pair of adjacent elements, in order, with the earlier element first.
When it returns a truthy value ([truthiness](frost:lang.expressions)), the later element joins the earlier one's run.
When it returns a falsy value, the later element begins a new run.
An empty Array gives an empty Array.

Comparing with `==` groups equal neighbors:

```frost
[1, 1, 2, 2, 1] @ chunk_by($($1 == $2))
#= {result: [[1, 1], [2, 2], [1]]}
```

The predicate compares each element with the one before it, not with the start of its run, so this splits the Array into rising runs:

```frost
[1, 2, 3, 2, 3, 1] @ chunk_by($($1 < $2))
#= {result: [[1, 2, 3], [2, 3], [1]]}
```

To group elements by a key a function gives them, wherever they are in the Array, use [`global@group_by`].

### `flatten`

Makes an Array with the nesting removed, putting each inner Array's elements where the inner Array was.

```frost illustrative
flatten(array)
flatten(array, depth)
```

Without `depth`, every level of nesting is removed.
With `depth`, only that many levels are removed, and a `depth` of `0` gives the Array unchanged.
Only Arrays are flattened: a Map, a String, or any other element stays as it is.
Raises an error if `depth` is negative.

```frost
def nested = [1, [2, [3, 4]], 5]

[flatten(nested), flatten(nested, 1)]
#= {result: [[1, 2, 3, 4, 5], [1, 2, [3, 4], 5]]}
```

[`global@flat_map`] maps and then flattens one level, in one step.

### `zip`

Pairs up the elements of two or more Arrays by position.

```
zip(first, second, ...more)
```

Every argument is an Array.
The result holds one Array per position, made of each argument's element at that position, in argument order.
It is as long as the shortest Array; extra elements in longer Arrays are ignored.

```frost
[1, 2, 3] @ zip(['a', 'b', 'c'])
#= {result: [[1, 'a'], [2, 'b'], [3, 'c']]}
```

With three Arrays, each position gives three elements:

```frost
zip([1, 2], [3, 4, 5], [6, 7, 8])
#= {result: [[1, 3, 6], [2, 4, 7]]}
```

To combine each position's elements with a function instead, use [`global@zip_with`].

### `zip_with`

Calls a function on the elements of two or more Arrays at each position, and returns an Array of the results.

```
zip_with(function, first, second, ...more)
```

`function` takes one argument per Array.
It is called once per position, in order, with the elements at that position.
As with [`global@zip`], the result is as long as the shortest Array.
`function` comes first, unlike in [`global@map`], because any number of Arrays follow it.

Any function of two arguments works with two Arrays, such as [`global@plus`]:

```frost
zip_with(plus, [1, 2, 3], [10, 20, 30])
#= {result: [11, 22, 33]}
```

A lambda gives each argument a name:

```frost
def prices = [3, 5, 2]
def quantities = [4, 1, 6]

zip_with(fn (price, quantity) -> price * quantity, prices, quantities)
#= {result: [12, 5, 12]}
```

### `xprod`

Makes every combination of one element from each of two or more Arrays: their Cartesian product.

```
xprod(first, second, ...more)
```

Every argument is an Array.
Each combination is an Array holding one element from each argument, in argument order.
The combinations come in order, with the last Array's element changing fastest.
If any argument is empty, there are no combinations, and the result is empty.

```frost
[1, 2] @ xprod(['a', 'b'])
#= {result: [[1, 'a'], [1, 'b'], [2, 'a'], [2, 'b']]}
```

To pass each combination to a function instead, use [`global@xprod_with`].

### `xprod_with`

Calls a function on every combination of one element from each of two or more Arrays, and returns an Array of the results.

```
xprod_with(function, first, second, ...more)
```

`function` takes one argument per Array.
It is called once per combination, in the order of [`global@xprod`].
If any Array is empty, `function` is never called, and the result is empty.
`function` comes first, as in [`global@zip_with`].

[`global@plus`] joins Strings:

```frost
xprod_with(plus, ['a', 'b'], ['1', '2'])
#= {result: ['a1', 'a2', 'b1', 'b2']}
```

The last Array changes fastest, so each color comes in every size before the next color:

```frost
def colors = ['red', 'blue']
def sizes = ['S', 'L']

xprod_with(fn (color, size) -> $'${color}-${size}', colors, sizes)
#= {result: ['red-S', 'red-L', 'blue-S', 'blue-L']}
```

## Iterating

These globals work through the elements of an Array, or the entries of a Map: they transform, select, combine, sort, search, and group them.
Frost has no loops, so these functions do that work instead ([`lang.overview`]).

### `map`

Calls a function on each element of an Array, or each entry of a Map, and returns the results.

```frost illustrative
map(collection, function)
```

Given an Array, `map` calls `function` with each element, in order, and returns an Array of the results, one for each element:

```frost
[1, 2, 3] @ map($($ * 10))
#= {result: [10, 20, 30]}
```

Given a Map, `map` calls `function` with two arguments, each entry's key and value, in key order ([`lang.types.collections`]).
The function must return a Map; anything else raises an error.
`map` merges the returned Maps into one Map, the result.
To change only the values or only the keys of a Map, [`global@map_values`] and [`global@map_keys`] are simpler.

Because `function` returns a Map, it can rename a key, drop an entry by returning `{}`, or add several entries.
Here it renames each key and drops the fruit that ran out:

```frost
def stock = {apple: 3, pear: 0, fig: 5}

stock @ map(fn (name, count) -> if count > 0: {[to_upper(name)]: count} else: {})
#= {result: {APPLE: 3, FIG: 5}}
```

When two of the returned Maps hold the same key, the later one wins.
For an Array, [`global@map_into`] merges the returned Maps in the same way.

[`global@flat_map`] turns each element into several, and [`global@each`] calls a function only for its effects.

### `flat_map`

Calls a function on each element of an Array and joins the results into one Array.

```frost illustrative
flat_map(array, function)
```

When `function` returns an Array, its elements go into the result in place of that element.
Any other value goes in as it is.
Only that one level is joined: an Array inside the returned Array stays an Array.

```frost
['a b', 'c'] @ flat_map(fn line -> line @ split(' '))
#= {result: ['a', 'b', 'c']}
```

[`global@map`] keeps each result as one element; [`global@flatten`] joins nested Arrays without calling a function.

### `filter`

Keeps the elements of an Array, or the entries of a Map, for which a predicate returns a truthy value.

```frost illustrative
filter(collection, predicate)
```

Given an Array, `filter` calls `predicate` with each element and returns an Array of the elements it keeps, in order.
Given a Map, it calls `predicate` with each entry's key and value and returns a Map of the entries it keeps.
Any result but `null` and `false` keeps the element or entry ([truthiness](frost:lang.expressions)).

```frost
[1, 2, 3, 4, 5] @ filter($($ % 2 == 1))
#= {result: [1, 3, 5]}
```

```frost
{apple: 2, pear: 0, fig: 5} @ filter(fn (name, count) -> count > 0)
#= {result: {apple: 2, fig: 5}}
```

[`global@reject`] keeps the rest instead, and [`global@partition`] returns both halves.
[`global@find`] returns only the first element that passes.

### `reject`

Keeps the elements of an Array, or the entries of a Map, for which a predicate returns a falsy value: the opposite of [`global@filter`].

```frost illustrative
reject(collection, predicate)
```

It takes the same arguments as `filter`, and calls `predicate` the same way.

```frost
[1, 2, 3, 4, 5] @ reject($($ % 2 == 1))
#= {result: [2, 4]}
```

### `reduce`

Combines the elements of an Array, or the entries of a Map, into one value.

```frost illustrative
reduce(collection, function)
reduce(collection, initial, function)
```

`reduce` keeps a running value, the accumulator.
For each element, in order, it calls `function` with the accumulator and the element, and the result becomes the new accumulator.
`reduce` returns the last accumulator.

With `initial`, the accumulator starts as `initial`.
Without it, the first element starts the accumulator, so `function` is first called with the first and second elements:

```frost
['a', 'b', 'c'] @ reduce(fn (so_far, letter) -> $'(${so_far} ${letter})')
#= {result: '((a b) c)'}
```

```frost
[4, 10, 6] @ reduce(100, fn (total, price) -> total + price)
#= {result: 120}
```

Without `initial`, an empty Array gives `null`.
For an Array of one element, `reduce` returns that element without calling `function`.
With `initial`, an empty Array or Map gives `initial`.
When three arguments are given, the second is always `initial`, even when it is `null` or a function.
Here [`global@plus`] is the function form of `+`:

```frost
[reduce([], plus), reduce([], 0, plus)]
#= {result: [null, 0]}
```

Given a Map, `reduce` calls `function` with three arguments: the accumulator, then each entry's key and value, in key order ([`lang.types.collections`]).
A Map needs `initial`: without it, `reduce` raises an error, even for an empty Map.

```frost
{apple: 2, pear: 3} @ reduce(0, fn (total, name, count) -> total + count)
#= {result: 5}
```

[`global@scan`] returns every accumulator along the way.
[`global@sum`] and [`global@product`] cover the most common reductions.

### `scan`

Combines the elements of an Array as [`global@reduce`] does, and returns the running value after each element.

```frost illustrative
scan(array, function)
scan(array, initial, function)
```

`scan` takes the same arguments as `reduce`, except that the collection must be an Array, and calls `function` the same way.
It returns an Array of each new accumulator, in order, instead of only the last one.
Either way there is one result for each element.
Without `initial`, the first result is the first element.
With `initial`, `initial` itself is not included.
An empty Array gives `[]`.

```frost
[[1, 2, 3, 4] @ scan(plus), [5, -2, 3] @ scan(100, plus)]
#= {result: [[1, 3, 6, 10], [105, 103, 106]]}
```

### `each`

Calls a function on each element of an Array, or each entry of a Map, for its effects.

```frost illustrative
each(collection, function)
```

Given an Array, `each` calls `function` with each element, in order.
Given a Map, it calls `function` with each entry's key and value, in key order ([`lang.types.collections`]):

```frost
{pear: 3, apple: 2} @ each(fn (name, count) -> print($'${name}: ${count}'))
#= {result: {apple: 2, pear: 3}, printed: ['apple: 2', 'pear: 3']}
```

`each` ignores what `function` returns and returns `collection` itself.
So it can sit in the middle of a chain of `@`:

```frost
[3, 1, 2] @ each(print) @ sorted()
#= {result: [1, 2, 3], printed: ['3', '1', '2']}
```

To keep what the function returns, use [`global@map`].
[`global@tap`] does the same for one value.

### `sum`

Adds up the elements of an Array.

```frost illustrative
sum(array)
```

`sum` adds the elements from first to last with `+`, so it also joins Strings, Bytes, or Arrays and merges Maps ([`lang.operators`]).
An empty Array gives `null`.
To get `0` for an empty Array, write `sum(array) or 0`.
`sum` raises an error wherever `+` would, such as for an Int overflow or two elements that cannot be added.

```frost
[sum([1, 2, 3, 4]), sum([1, 2.5]), sum(['a', 'b']), sum([])]
#= {result: [10, 3.5, 'ab', null]}
```

### `product`

Multiplies the elements of an Array.

```frost illustrative
product(array)
```

`product` multiplies the elements from first to last with `*` ([`lang.operators`]).
An empty Array gives `null`.
`product` raises an error wherever `*` would, such as for an Int overflow.

```frost
[product([1, 2, 3, 4]), product([2, 3.0]), product([])]
#= {result: [24, 6.0, null]}
```

### `sorted`

Returns the elements of an Array in order, least first.

```frost illustrative
sorted(array)
sorted(array, comparator)
```

Without `comparator`, `sorted` orders the elements with `<` (see [`lang.operators`] for how values order).
Raises an error if two elements cannot be ordered, such as two Maps, or a String and an Int.
The sort is stable: elements that order as equal, such as `1` and `1.0`, keep their order from `array`.

```frost
[sorted([3, 1, 2]), sorted(['pear', 'apple', 'fig'])]
#= {result: [[1, 2, 3], ['apple', 'fig', 'pear']]}
```

`comparator` takes the place of `<`.
`comparator(a, b)` returns a truthy value when `a` should come before `b`.
It is a less-than test, not a function returning a negative, zero, or positive number.
When `comparator` is falsy both ways (a tie), the two elements keep their order from `array`.
Here the longest words come first, and `'kiwi'` stays ahead of `'pear'`:

```frost
['kiwi', 'fig', 'banana', 'pear'] @ sorted(fn (a, b) -> len(a) > len(b))
#= {result: ['banana', 'kiwi', 'pear', 'fig']}
```

If `comparator` does not describe a consistent order, the result holds the same elements in an unspecified order.
[`global@greater_than`] as `comparator` puts the greatest element first.

To sort by one property of each element, [`global@sort_by`] is simpler.
[`global@minimum`] and [`global@maximum`] find one end without sorting.

### `sort_by`

Sorts the elements of an Array by a key that a function returns for each.

```frost illustrative
sort_by(array, function)
```

`sort_by` calls `function` once on each element, then orders the elements by the results with `<`, least first.
The sort is stable: elements with equal keys keep their order from `array`.
Raises an error if two of the keys cannot be ordered ([`lang.operators`]).

```frost
def people = [{name: 'Cy', age: 41}, {name: 'Al', age: 29}, {name: 'Bo', age: 35}]

people @ sort_by($($.age)) @ map($($.name))
#= {result: ['Al', 'Bo', 'Cy']}
```

[`global@index`] makes a function that reads one key, so `sort_by(people, index('age'))` sorts the same way.
For the greatest first, use [`global@sorted`] with a comparator.

### `minimum`

Returns the least element of an Array.

```frost illustrative
minimum(array)
minimum(array, comparator)
```

Without `comparator`, `minimum` compares the elements with `<`.
`comparator` takes the place of `<`: it is the same less-than test that [`global@sorted`] takes.
If several elements tie for least, `minimum` returns the first of them.
An empty Array gives `null`.
Without `comparator`, `minimum` raises an error if two elements cannot be ordered ([`lang.operators`]).

```frost
minimum([3, 1, 2])
#= {result: 1}
```

Here the comparator puts shorter words first, and words of the same length in alphabetical order:

```frost
defn shorter(a, b) -> if len(a) == len(b): a < b else: len(a) < len(b)

['pear', 'fig', 'kiwi', 'bee'] @ minimum(shorter)
#= {result: 'bee'}
```

[`global@maximum`] returns the greatest element, and [`global@min_by`] compares a key of each element.
[`std.math.min`] returns the lesser of two numbers.

### `maximum`

Returns the greatest element of an Array.

```frost illustrative
maximum(array)
maximum(array, comparator)
```

Without `comparator`, `maximum` compares the elements with `<`.
`comparator` takes the place of `<`: it is the same less-than test that [`global@sorted`] takes, not a greater-than test.
If several elements tie for greatest, `maximum` returns the first of them.
An empty Array gives `null`.
Without `comparator`, `maximum` raises an error if two elements cannot be ordered ([`lang.operators`]).

```frost
maximum([3, 1, 2])
#= {result: 3}
```

Here the comparator puts shorter words first, and words of the same length in alphabetical order.
So the greatest is the longest word that comes last alphabetically:

```frost
defn shorter(a, b) -> if len(a) == len(b): a < b else: len(a) < len(b)

['pear', 'fig', 'kiwi', 'bee'] @ maximum(shorter)
#= {result: 'pear'}
```

[`global@minimum`] returns the least element, and [`global@max_by`] compares a key of each element.
[`std.math.max`] returns the greater of two numbers.

### `min_by`

Returns the element of an Array for which a function returns the least key.

```frost illustrative
min_by(array, function)
```

`min_by` calls `function` once on each element and compares the results with `<`.
If several elements tie for the least key, `min_by` returns the first of them.
An empty Array gives `null`.
Raises an error if two of the keys cannot be ordered ([`lang.operators`]).

```frost
def people = [{name: 'Cy', age: 41}, {name: 'Al', age: 29}, {name: 'Bo', age: 35}]

people @ min_by($($.age))
#= {result: {name: 'Al', age: 29}}
```

### `max_by`

Returns the element of an Array for which a function returns the greatest key.

```frost illustrative
max_by(array, function)
```

`max_by` calls `function` once on each element and compares the results with `<`.
If several elements tie for the greatest key, `max_by` returns the first of them.
An empty Array gives `null`.
Raises an error if two of the keys cannot be ordered ([`lang.operators`]).
Here `'kiwi'` and `'pear'` tie for longest, and the first wins:

```frost
['fig', 'kiwi', 'pear'] @ max_by(len)
#= {result: 'kiwi'}
```

### `any`

Tests whether any element of an Array passes a predicate.

```frost illustrative
any(array)
any(array, predicate)
```

`any` calls `predicate` on the elements in order.
At the first truthy result, it returns `true` without calling `predicate` on the rest.
Otherwise it returns `false`.
An empty Array gives `false`.
Without `predicate`, `any` tests whether any element is itself truthy ([truthiness](frost:lang.expressions)).

```frost
[[1, 5, 2] @ any($($ > 4)), [null, false] @ any()]
#= {result: [true, false]}
```

[`global@all`] and [`global@none`] test the other ways; [`global@find`] returns the element that passes.
[`global@contains`] tests whether an Array holds a given value.

### `all`

Tests whether every element of an Array passes a predicate.

```frost illustrative
all(array)
all(array, predicate)
```

`all` calls `predicate` on the elements in order.
At the first falsy result, it returns `false` without calling `predicate` on the rest.
Otherwise it returns `true`.
An empty Array gives `true`.
Without `predicate`, `all` tests whether every element is itself truthy ([truthiness](frost:lang.expressions)).

```frost
[[1, 5, 2] @ all($($ > 0)), [1, 0, null] @ all()]
#= {result: [true, false]}
```

### `none`

Tests whether no element of an Array passes a predicate.

```frost illustrative
none(array)
none(array, predicate)
```

`none` calls `predicate` on the elements in order.
At the first truthy result, it returns `false` without calling `predicate` on the rest.
Otherwise it returns `true`.
An empty Array gives `true`.
Without `predicate`, `none` tests whether no element is itself truthy ([truthiness](frost:lang.expressions)).

```frost
[[1, 5, 2] @ none($($ > 4)), [null, false] @ none()]
#= {result: [false, true]}
```

### `find`

Returns the first element of an Array that passes a predicate.

```frost illustrative
find(array, predicate)
```

`find` calls `predicate` on the elements in order.
It returns the first element for which `predicate` returns a truthy value, without calling it on the rest.
If no element passes, `find` returns `null`.

```frost
[[3, 8, 12] @ find($($ > 5)), [3, 8, 12] @ find($($ > 20))]
#= {result: [8, null]}
```

Since an element may itself be `null`, a `null` result can also mean a match; [`global@find_index`] tells the two apart.
[`global@filter`] returns every element that passes.

### `find_index`

Returns the index of the first element of an Array that passes a predicate.

```frost illustrative
find_index(array, predicate)
```

`find_index` calls `predicate` on the elements in order.
It returns the index of the first element for which `predicate` returns a truthy value, counting from 0, without calling it on the rest.
If no element passes, `find_index` returns `null`.

```frost
[[3, 8, 12] @ find_index($($ > 5)), [3, 8, 12] @ find_index($($ > 20))]
#= {result: [1, null]}
```

### `unique`

Removes repeated values from an Array, keeping the first of each.

```frost illustrative
unique(array)
```

`unique` compares elements with `==` and keeps the first of each, in their original order.
Values of different types are never equal, so `1` and `1.0` both stay ([`lang.operators`]).

```frost
[unique([3, 1, 3, 2, 1]), unique([1, 1.0, 1])]
#= {result: [[3, 1, 2], [1, 1.0]]}
```

[`global@unique_by`] compares a key of each element instead.

### `unique_by`

Keeps the first element of an Array for each key that a function returns.

```frost illustrative
unique_by(array, function)
```

`unique_by` calls `function` once on each element.
It keeps the first element for each distinct key (compared with `==`), in their original order.

```frost
['apple', 'avocado', 'banana', 'blueberry', 'cherry'] @ unique_by(fn word -> take(word, 1))
#= {result: ['apple', 'banana', 'cherry']}
```

### `group_by`

Groups the elements of an Array by a key that a function returns for each.

```frost illustrative
group_by(array, function)
```

`group_by` calls `function` once on each element and returns a Map.
The Map has one entry for each distinct result of `function`.
Its value is an Array of the elements that produced that result, in their original order.
`group_by` raises an error if `function` returns a value that cannot be a Map key, such as `null` ([`lang.types.collections`]).

```frost
['pear', 'fig', 'plum', 'kiwi'] @ group_by(len)
#= {result: {[3]: ['fig'], [4]: ['pear', 'plum', 'kiwi']}}
```

[`global@count_by`] returns only the size of each group, and [`global@partition`] splits an Array in two by a predicate.
[`global@chunk_by`] splits an Array into runs of adjacent elements instead.

### `count_by`

Counts the elements of an Array by a key that a function returns for each.

```frost illustrative
count_by(array, function)
```

`count_by` calls `function` once on each element and returns a Map.
The Map has one entry for each distinct result of `function`.
Its value is the number of elements that produced that result.
`count_by` raises an error if `function` returns a value that cannot be a Map key, such as `null` ([`lang.types.collections`]).
Here [`global@id`] returns each element itself, so the count is of equal elements:

```frost
['a', 'b', 'a', 'c', 'a'] @ count_by(id)
#= {result: {a: 3, b: 1, c: 1}}
```

[`global@group_by`] returns the elements of each group.

### `partition`

Splits an Array in two by a predicate.

```frost illustrative
partition(array, predicate)
```

`partition` returns a Map with two entries.
`pass` holds the elements for which `predicate` returns a truthy value, and `fail` holds the rest, each in their original order.

```frost
[1, 2, 3, 4, 5] @ partition($($ % 2 == 1))
#= {result: {pass: [1, 3, 5], fail: [2, 4]}}
```

A Map pattern destructures the result into its two halves:

```frost
def {pass, fail} = [3, -1, 4, -5] @ partition($($ >= 0))

[pass, fail]
#= {result: [[3, 4], [-1, -5]]}
```

[`global@filter`] and [`global@reject`] return one half each.

## Output and errors

These functions print output and fill in message templates.
They also raise errors, catch them, and check conditions.

### `print`

Writes a value as a line of output.

```frost illustrative
print(value)
```

A String is written as its text.
Any other value is written the way [`global@to_string`] writes it.
`print` returns `null`:

```frost
print('hello')
print([1, 'a'])
#= {result: null, printed: ['hello', '[ 1, "a" ]']}
```

`print` takes exactly one argument.
To print several values on one line, build one String from them, such as with a format String ([`lang.types.text`]):

```frost
def name = 'Ada'
def age = 36
print($'${name} is ${age}')
#= {result: null, printed: ['Ada is 36']}
```

The host decides where the output goes; the `frost` command writes it to standard output.
To write to standard output or standard error specifically, use [`std.os.stdout.writeln`] or [`std.os.stderr.writeln`].

### `mformat`

Fills in the placeholders of a template String from a Map.

```frost illustrative
mformat(template, replacements)
```

`template` is a String, and `replacements` is a Map.
Each placeholder `${key}` in `template` is replaced by the value of `key` in `replacements`.
That value is written the way [`global@to_string`] writes it.
`mformat` returns the filled-in String:

```frost
'Hello, ${name}! You are ${age}.' @ mformat({name: 'Ada', age: 36})
#= {result: 'Hello, Ada! You are 36.'}
```

In a format String (`$'...'`, [`lang.types.text`]), each interpolation is code, fixed when the script is written.
A template for `mformat` is ordinary data, so it can come from anywhere, such as a Map of messages:

```frost
def messages = {
    welcome: 'Welcome, ${name}!',
    goodbye: 'Goodbye, ${name}.',
}

messages.goodbye @ mformat({name: 'Ada'})
#= {result: 'Goodbye, Ada.'}
```

A key is written like a name: ASCII letters, digits, and underscores, not starting with a digit.
A key may also be `$`, `$$`, or `$` followed by one digit.
Entries of `replacements` that no placeholder uses are ignored.
A `${` inside a replacement value is kept as it is, not filled in.

`\$` in `template` gives a `$` that does not begin a placeholder, and `\\` gives one backslash.
Any other backslash, a `$` not followed by `{`, and a brace outside a placeholder are kept as written.
In a quoted String, the backslash must itself be escaped, so a raw String is often easier.
A raw String is written between `R'(` and `)'`, and has no escapes of its own ([`lang.types.text`]):

```frost
R'(\${name} becomes ${name})' @ mformat({name: 'Ada'})
#= {result: '${name} becomes Ada'}
```

Raises an error if a placeholder's key is not in `replacements`, if a placeholder has no closing `}`, or if a placeholder's key is not one of the forms above:

```frost
'Dear ${title} ${surname},' @ mformat({surname: 'Lovelace'})
#= {raises: 'title'}
```

[`global@mprint`] prints the String that `mformat` returns.

### `mprint`

Prints a String filled in from a Map.

```frost illustrative
mprint(template, replacements)
```

`mprint` prints the String that [`global@mformat`] returns for the same arguments, as [`global@print`] would, and returns `null`:

```frost
mprint('${count} files copied', {count: 3})
#= {result: null, printed: ['3 files copied']}
```

It raises an error wherever `mformat` does, and then prints nothing.

### `debug_dump`

Returns a String showing a value, with any String in quotes.

```frost illustrative
debug_dump(value)
```

`debug_dump` writes a value the way [`global@to_string`] does, except that a String value itself is quoted and escaped, as it would be inside an Array.
This shows exactly what a String holds, such as spaces at its ends:

```frost
[to_string(' hi '), debug_dump(' hi ')]
#= {result: [' hi ', '" hi "']}
```

Like `to_string`, it abbreviates a very deeply nested or very large Array or Map.
`debug_dump` accepts any value and never raises an error.
To show a large value over several lines, use [`global@pretty`].

### `error`

Raises an error carrying a value.

```frost illustrative
error(value)
```

`value` becomes the error's payload, and may be of any type.
`error` never returns: the error passes up until something catches it or it stops the script ([`lang.errors`]):

```frost
defn withdraw(balance, amount) ->
    if amount > balance: error('insufficient funds')
    else: balance - amount

withdraw(50, 80)
#= {raises: 'insufficient funds'}
```

A String is the usual payload.
A Map can carry details for the code that catches the error.
[`global@try_call`] gives the payload back unchanged:

```frost
def outcome = try_call(fn -> error({code: 404, path: '/missing'}))
outcome.error.code
#= {result: 404}
```

When nothing catches the error, the script stops, and the host receives the error.
Its message is the payload: a String as it is, and any other value as [`global@to_string`] writes it, shortened if it is long.
The `frost` command writes the message to standard error.

To end the run so that nothing can catch it, use [`global@fatal`].
To raise an error only when a condition fails, use [`global@assert`].

### `try_call`

Calls a function and catches any error it raises.

```frost illustrative
try_call(function)
try_call(function, arguments)
```

`try_call(function)` calls `function` with no arguments.
`try_call(function, arguments)` calls it with each element of the Array `arguments` as one argument, as [`global@call`] does.
`try_call` returns a Map that tells whether the call succeeded:

- When the function returns, the Map is `{ok: true, value: ...}`, where `value` is what the function returned, even `null`.
- When it raises an error, the Map is `{ok: false, error: ..., trace: ...}`, where `error` is the error's payload, and `trace` is an Array of Strings naming the functions on the call stack when the error was raised.

The Map holds only these keys, so reading `error` from a success, or `value` from a failure, raises an error.
Test `ok` first, or match on the result ([`lang.patterns`]):

```frost
def returned = try_call($($1 + $2), [1, 2])
def raised = try_call(fn -> error('failed'))
[returned.ok, returned.value, raised.ok, raised.error]
#= {result: [true, 3, false, 'failed']}
```

```frost
defn summarize(outcome) -> match outcome {
    {ok: true, value} => $'got ${value}',
    {ok: false, error} => $'failed: ${error}',
}

summarize(try_call(fn -> error('disk full')))
#= {result: 'failed: disk full'}
```

For an error the language raises, such as a division by zero, the payload is its message, a String.
For an error raised with [`global@error`], the payload is the value passed to `error`, unchanged.

`try_call` catches every runtime error raised during the call, however deep.
This includes errors in callbacks from globals such as [`global@map`], and errors from [`global@import`].
It also catches an error from calling `function` with the wrong number of arguments.
It does not catch [`global@fatal`].
`try_call` raises an error if `function` is not a Function or if `arguments` is not an Array; it does not catch that error.
[`lang.errors`] describes catching in general, including nested `try_call`s.

The trace is the call stack at the error, innermost first.
It leaves out each function that made a tail call.
A tail call takes the place of its caller on the stack instead of adding to it, which is what lets a tail-recursive function loop without using more memory ([`lang.functions`]).
A function made by `defn` or a named lambda is named by its function name ([`lang.functions`]).
A lambda that `def` binds to a name is named by that name, and any other lambda is named `<lambda>`.
A global is in the trace like any other function, if it raised the error or called a function that did:

```frost
defn half(n) -> {
    assert(n % 2 == 0, $'${n} is odd')
    n / 2
}

defn report(n) -> $'half of ${n} is ${half(n)}'

try_call(report, [3]).trace
#= {result: ['assert', 'half', 'report']}
```

A function called with the wrong number of arguments never starts, so it is not in the trace.
When that function is `function` itself, the trace is empty.

### `fatal`

Ends the script's run at once, passing a value to the host.

```frost illustrative
fatal(value)
```

A script calls `fatal` when it cannot continue, such as when it is given bad input.
Unlike an error, it cannot be caught: [`global@try_call`] does not stop it, even when `fatal` is called from a callback.
Nothing after it runs, and the host receives the value as it would an uncaught error:

```frost
defn check(x) -> if x < 0: fatal('negative input') else: x

def outcome = try_call(fn -> [1, -2, 3] @ map(check))
[outcome.ok, 'unreached']
#= {raises: 'negative input'}
```

`value` may be of any type.
The host can tell that the script called `fatal`, and it decides what to do with the value.

A `fatal` in an imported module ends only that module's run.
The call to [`global@import`] then raises an ordinary error, which the importer can catch with `try_call` ([`lang.modules`]).

### `assert`

Raises an error if a condition is falsy, and otherwise returns the condition.

```frost illustrative
assert(condition)
assert(condition, message)
```

When `condition` is truthy ([`lang.expressions`]), `assert` returns it unchanged, so a check can wrap the value it checks:

```frost
def port = assert(to_int('8080'), 'port must be a number')
port + 1
#= {result: 8081}
```

When `condition` is `null` or `false`, `assert` raises an error.
With a String `message`, the error's payload is a String that contains `message`:

```frost
assert(to_int('eighty'), 'port must be a number')
#= {raises: 'port must be a number'}
```

With no `message`, the payload is a String saying that an assertion failed.
With a `message` of any other type, the payload is that value itself, as [`global@error`] raises it.

## Working with functions

These globals work with functions and their arguments: calling them, building new ones that fill in or reorder arguments, chaining calls, and skipping `null`.
[`lang.functions`] describes lambdas themselves, and [`lang.expressions`] describes calls.

### `id`

Returns its argument unchanged.

```frost illustrative
id(value)
```

It is useful where a function is expected, such as keeping the truthy elements of an Array with [`global@filter`]:

```frost
[1, null, 2, false] @ filter(id)
#= {result: [1, 2]}
```

### `call`

Calls a function with the elements of an Array as its arguments.

```frost illustrative
call(function)
call(function, arguments)
```

`call` returns the result of calling `function` with each element of `arguments` as one argument.
Without `arguments`, it calls `function` with no arguments.
Frost has no syntax for passing an Array's elements as arguments, so `call` does it:

```frost
def point = [3, 4]

call(fn (x, y) -> x * x + y * y, point)
#= {result: 25}
```

Only the outer Array is taken apart: an element that is itself an Array arrives as one argument.

```frost
call(collect, [[1, 2], 3])
#= {result: [[1, 2], 3]}
```

Raises an error if `function` is not a Function, if `arguments` is not an Array, or if `function` cannot take that many arguments, as a direct call would.
[`lang.functions`] shows `call` passing a rest parameter's Array on to another function.
[`global@spread`] makes a function that calls `function` this way.

### `and_then`

Calls a function on a value, unless the value is `null`.

```frost illustrative
and_then(value, function)
```

If `value` is `null`, `and_then` returns `null` without calling `function`.
Otherwise it returns the result of calling `function` with `value`.
Only `null` is skipped: `false` is passed to `function` like any other value.
This chains a step onto one that may return `null`, such as [`global@to_int`]:

```frost
defn double_text(text) -> to_int(text) @ and_then($($ * 2))

[double_text('21'), double_text('many')]
#= {result: [42, null]}
```

Raises an error if `function` is not a Function, even when `value` is `null`.
[`global@or_else`] handles the `null` case instead.

### `or_else`

Returns a value, or calls a function for a fallback if the value is `null`.

```frost illustrative
or_else(value, function)
```

If `value` is not `null`, `or_else` returns `value` without calling `function`, so the fallback is computed only when it is needed.
If `value` is `null`, `or_else` calls `function` with no arguments and returns its result.
Only `null` is replaced: `false` is kept, unlike with the `or` operator ([`lang.operators`]).
Here [`global@dig`] returns `null` for the missing key:

```frost
def settings = {verbose: false}

[
    settings @ dig('verbose') @ or_else(fn -> true),
    settings @ dig('color') @ or_else(fn -> 'auto'),
]
#= {result: [false, 'auto']}
```

Raises an error if `function` is not a Function, even when `value` is not `null`.
[`global@and_then`] handles the other case.

### `inv`

Makes a function that applies `not` to another function's result.

```frost illustrative
inv(function)
```

The new function passes all its arguments to `function`.
It returns `true` if the result is falsy and `false` if it is truthy, so it always returns a Bool ([truthiness](frost:lang.expressions)).

```frost
[1, null, 2] @ filter(inv(is_null))
#= {result: [1, 2]}
```

Raises an error if `function` is not a Function.
[`global@reject`] does the same as [`global@filter`] with `inv`.

### `curry`

Makes a function that calls another with its first arguments filled in.

```
curry(function, ...fixed)
```

The new function calls `function` with the `fixed` arguments first, then the arguments it is given, and returns the result.
(This is often called partial application.)
Any number of arguments may be fixed, zero included.

```frost
[1, 2, 3] @ map(curry(plus, 10))
#= {result: [11, 12, 13]}
```

```frost
curry(collect, 1, 2)(3, 4)
#= {result: [1, 2, 3, 4]}
```

The new function calls `function` once, with the fixed arguments followed by its own.
It does not wait for more arguments: if there are too few for `function`, the call raises an error, as a direct call would.

```frost
curry(fn (a, b, c) -> [a, b, c], 1)(2)
#= {raises: '3 arguments'}
```

Raises an error if `function` is not a Function.
[`global@bcurry`] fills in the last arguments instead.

### `bcurry`

Makes a function that calls another with its last arguments filled in.

```
bcurry(function, ...fixed)
```

The new function calls `function` with the arguments it is given first, then the `fixed` arguments, and returns the result.
It suits a function whose first parameter is the value being worked on, such as [`global@split`]:

```frost
['a,b', 'c'] @ map(bcurry(split, ','))
#= {result: [['a', 'b'], ['c']]}
```

```frost
bcurry(collect, 1, 2)(3, 4)
#= {result: [3, 4, 1, 2]}
```

Raises an error if `function` is not a Function.
As with [`global@curry`], which fills in the first arguments instead, the new function calls `function` once.
That call raises an error if the arguments are too few or too many for `function`.

### `collect`

Returns its arguments as an Array.

```
collect(...values)
```

Each argument becomes one element, so an Array argument stays whole:

```frost
collect(1, [2, 3], null)
#= {result: [1, [2, 3], null]}
```

With no arguments, `collect` returns `[]`.

### `spread`

Makes a function that takes an Array and calls another function with its elements.

```frost illustrative
spread(function)
```

`spread(function)(array)` is the same as `call(function, array)` ([`global@call`]).
It suits Arrays that hold one call's arguments, such as the pairs [`global@zip`] makes:

```frost
zip(['a', 'b'], [1, 2]) @ map(spread(fn (key, n) -> key + to_string(n)))
#= {result: ['a1', 'b2']}
```

Raises an error if `function` is not a Function.
The new function raises an error if it is not given exactly one argument, or if that argument is not an Array.

### `rev_args`

Makes a function that passes its arguments to another function in reverse order.

```frost illustrative
rev_args(function)
```

Only the order of the arguments changes; an Array argument is not reversed.

```frost
rev_args(collect)([1, 2], 3)
#= {result: [3, [1, 2]]}
```

For example, `rev_args(minus)(1, 10)` calls `minus(10, 1)` ([`global@minus`]):

```frost
rev_args(minus)(1, 10)
#= {result: 9}
```

Raises an error if `function` is not a Function.

### `tap`

Calls a function on a value for its effect, then returns the value.

```frost illustrative
tap(value, function)
```

`tap` calls `function` with `value` as its only argument, ignores the result, and returns `value`.
In a pipeline, it shows an intermediate value without changing it:

```frost
[3, 1, 2]
    @ sorted()
    @ tap(fn xs -> print($'sorted ${len(xs)} numbers'))
    @ map($($ * 10))
#= {result: [10, 20, 30], printed: ['sorted 3 numbers']}
```

Raises an error if `function` is not a Function.

### `const`

Makes a function that ignores its arguments and returns `value`.

```frost illustrative
const(value)
```

```frost
[1, 2, 3] @ map(const('x'))
#= {result: ['x', 'x', 'x']}
```

### `compose`

Chains functions into one that runs them left to right, passing each result to the next.

```
compose(first, second, ...more)
```

The new function passes all its arguments to `first`, then calls `second` with the result, and so on.
It returns the result of the last function:

```frost
compose($($ + 1), $($ * 2))(3)
#= {result: 8}
```

```frost
['  Hi ', 'yo '] @ map(compose(trim, to_upper))
#= {result: ['HI', 'YO']}
```

Only `first` receives the new function's arguments.
Every later function is called with exactly one argument, the result before it:

```frost
compose(plus, $($ * 2))(3, 4)
#= {result: 14}
```

Raises an error if given fewer than two arguments, or if any argument is not a Function.

### `mutual`

Builds functions that call each other.

```frost illustrative
mutual(functions)
```

A name is bound only from its definition on, so two `defn`s cannot call each other by name ([`lang.bindings`]).
`mutual` lets them.

`functions` is a Map of functions.
Write each one with an extra first parameter, which receives `functions` itself.
To call another of them, pass that Map along, as `fns @ fns.is_odd(n - 1)` does below.
`mutual` returns a Map with the same keys, whose functions supply that first argument themselves, so a caller passes only the rest: `is_even(10)` passes only `n`.

```frost
def {is_even, is_odd} = mutual({
    is_even: fn (fns, n) -> if n == 0: true else: fns @ fns.is_odd(n - 1),
    is_odd: fn (fns, n) -> if n == 0: false else: fns @ fns.is_even(n - 1),
})

[is_even(10), is_odd(10)]
#= {result: [true, false]}
```

Raises an error if `functions` is not a Map, or if any of its values is not a Function.

## Modules and state

These functions load modules and tell a script whether it was imported.
`mutable_cell` makes a cell: a container whose contents a script can replace.

### `import`

Loads a module by name and returns its value.

```frost illustrative
import(name)
```

`name` is a String naming the module, such as `'std.math'`.
The host decides which module names exist and what each module contains.
For the kinds of module and how a name finds one, see [`lang.modules`].

The value of a standard library module is a Map of its functions and values.
An extension's value is usually a Map too.
The value of a file module is the Map of its exports.

```frost
def math = import('std.math')
math.sqrt(16.0)
#= {result: 4.0}
```

In the standard library and extensions, a longer dotted name imports one piece of a module, such as a submodule or a single function.
`import('std.math.sqrt')` returns the function [`std.math.sqrt`]:

```frost
def sqrt = import('std.math.sqrt')
sqrt(9.0)
#= {result: 3.0}
```

To bind only some of a module's functions, destructure its value with a Map pattern:

```frost
def {floor, ceil} = import('std.math')
[floor(2.5), ceil(2.5)]
#= {result: [2, 3]}
```

Whether importing a file module a second time runs it again is the host's choice.

`import` raises an error if:

- `name` is not a String, or is empty;
- the host has no module of that name;
- the name goes past a single function or value, as `'std.math.sqrt.x'` does;
- a file module fails to load.

To catch any of these errors, call `import` through [`global@try_call`].
For example, the host has no module named `std.nope`:

```frost
import('std.nope')
#= {raises: 'not resolve'}
```

### `imported`

Returns `true` if another script imported the running script, and `false` if the host ran it directly.

```frost illustrative
imported()
```

Code under `if not imported():` runs only when the script is run directly.
Write the call with its parentheses: the bare name `imported` is a function, and every function is truthy ([truthiness](frost:lang.expressions)).

```frost
export defn greet(name) -> $'hello, ${name}'

if not imported(): print(greet('world'))
#= {result: null, printed: ['hello, world']}
```

See [`lang.modules`] for importing and exports.

### `mutable_cell`

Makes a cell: a container holding one value, which the script can replace with another value.

```frost illustrative
mutable_cell()
mutable_cell(initial)
```

The cell starts out holding `initial`, or `null` without it.
Its functions are described under `cell` below.
Replacing a cell's value does not change the old value: code that already has the old value still sees it unchanged.

Every binding to a cell, and every function that captures it, sees the same contents.
Here `bump` stores a new count with `exchange`, which returns the old one:

```frost
def count = mutable_cell(0)
defn bump() -> count.exchange(count.get() + 1)

bump()
bump()
count.get()
#= {result: 2}
```

A cell may not hold a Function, nor a value with a Function anywhere inside it.
It may hold an Opaque only when Frost can prove that holding it cannot leak memory.
In practice, that means an Opaque that cannot hold a Function.
`mutable_cell` raises an error if the cell cannot hold `initial`:

```frost
mutable_cell([1, fn x -> x])
#= {raises: 'Function'}
```

See [`lang.overview`] for immutability.

### `cell` {.type}

A cell, as [`global@mutable_cell`] makes it: a Map of the functions `get`, `exchange`, and `take`, all acting on the one value the cell holds.

#### `cell.get`

Returns the value the cell holds.

```frost illustrative
cell.get()
```

```frost
def greeting = mutable_cell('hello')
greeting.get()
#= {result: 'hello'}
```

#### `cell.exchange`

Puts a new value in the cell and returns the value it held before.

```frost illustrative
cell.exchange(value)
```

```frost
def latest = mutable_cell(1)
def previous = latest.exchange(2)
[previous, latest.get()]
#= {result: [1, 2]}
```

`exchange` raises an error if the cell cannot hold `value` (see [`global@mutable_cell`]); the cell then keeps its old value.

#### `cell.take`

Returns the value the cell holds and leaves `null` in its place, as `cell.exchange(null)` does.

```frost illustrative
cell.take()
```

```frost
def pending = mutable_cell(['a', 'b'])
[pending.take(), pending.get()]
#= {result: [['a', 'b'], null]}
```
