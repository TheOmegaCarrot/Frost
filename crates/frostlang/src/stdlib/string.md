# String

The `std.string` module adds text functions to the ones the globals provide:
finding and counting substrings, removing a prefix or suffix, taking a String apart into characters and code points,
testing what kind of characters a String holds, padding a String to a width,
and readers and writers that work on text in memory.

```frost illustrative
def string = import('std.string')
```

A position or a width in a String counts characters, as [`global@len`] does ([`lang.types.text`]).

## Searching

These functions accept a String or Bytes for each argument, in any mix.
When either argument is Bytes, positions count octets instead of characters.

### `index_of`

Finds where a substring first occurs in a String.

```frost illustrative
string.index_of(text, substring)
```

Returns the position where `substring` first starts in `text`, counting from 0,
or `null` if `text` does not contain `substring`.
The empty String is found at position 0.
Raises an error if `text` or `substring` is neither a String nor Bytes.

```frost
'hello world' @ string.index_of('o')
#= {result: 4}
```

```frost
'hello world' @ string.index_of('xyz')
#= {result: null}
```

A position counts characters, but octets when Bytes are involved:

```frost
['h\u{e9}llo' @ string.index_of('l'), 'h\u{e9}llo' @ string.index_of(x'6c')]
#= {result: [2, 3]}
```

[`last_index_of`] finds the last occurrence, and [`global@contains`] tests whether there is one.

### `last_index_of`

Finds where a substring last occurs in a String.

```frost illustrative
string.last_index_of(text, substring)
```

Returns the position where the last occurrence of `substring` starts in `text`, counting from 0,
or `null` if `text` does not contain `substring`.
The empty String is found at the end, at the position equal to the length of `text`.
Raises an error if `text` or `substring` is neither a String nor Bytes.

```frost
'hello world' @ string.last_index_of('o')
#= {result: 7}
```

[`index_of`] finds the first occurrence.

### `count`

Counts how many times a substring occurs in a String, without overlaps.

```frost illustrative
string.count(text, substring)
```

Returns the number of occurrences of `substring` in `text` that do not overlap, or `0` if there are none.
Raises an error if `substring` is empty, or if `text` or `substring` is neither a String nor Bytes.

```frost
'banana' @ string.count('an')
#= {result: 2}
```

```frost
'aaaa' @ string.count('aaa')
#= {result: 1}
```

## Stripping

These functions accept a String or Bytes for each argument, in any mix.
When either argument is Bytes, the result is Bytes, even when nothing is removed.

### `strip_prefix`

Removes a prefix from a String, if the String starts with it.

```frost illustrative
string.strip_prefix(text, prefix)
```

Returns `text` without `prefix` if `text` starts with `prefix`, and `text` unchanged if it does not.
Raises an error if `text` or `prefix` is neither a String nor Bytes.

```frost
'--verbose' @ string.strip_prefix('--')
#= {result: 'verbose'}
```

```frost
'verbose' @ string.strip_prefix('--')
#= {result: 'verbose'}
```

Only one copy of `prefix` is removed:

```frost
'aaa' @ string.strip_prefix('a')
#= {result: 'aa'}
```

[`global@starts_with`] tests for a prefix without removing it.

### `strip_suffix`

Removes a suffix from a String, if the String ends with it.

```frost illustrative
string.strip_suffix(text, suffix)
```

Returns `text` without `suffix` if `text` ends with `suffix`, and `text` unchanged if it does not.
Only one copy of `suffix` is removed.
Raises an error if `text` or `suffix` is neither a String nor Bytes.

```frost
'report.csv' @ string.strip_suffix('.csv')
#= {result: 'report'}
```

[`global@ends_with`] tests for a suffix without removing it.

## Characters

### `chars`

Splits a String into its characters.

```frost illustrative
string.chars(text)
```

Returns an Array of Strings, one for each character, in order.
An empty String gives an empty Array.
Raises an error if `text` is not a String.

```frost
string.chars('h\u{e9}!')
#= {result: ['h', '\u{e9}', '!']}
```

A letter followed by a combining accent is two characters ([`lang.types.text`]), so it gives two Strings.
[`global@split`] with an empty separator gives the same result.

### `to_code_points`

Converts a String to the code points of its characters.

```frost illustrative
string.to_code_points(text)
```

Returns an Array of Ints, the Unicode code point of each character, in order.
An empty String gives an empty Array.
Raises an error if `text` is not a String.

```frost
string.to_code_points('Hi\u{e9}')
#= {result: [72, 105, 233]}
```

[`from_code_points`] converts back.
[`std.encoding.to_ints`] gives one Int for each octet of a String's UTF-8 encoding instead, and [`global@to_bytes`] gives those octets as Bytes.

### `from_code_points`

Makes a String from an Array of Unicode code points.

```frost illustrative
string.from_code_points(code_points)
```

`code_points` is an Array of Ints.
Returns the String with one character for each Int, in order,
or `null` if any Int is not a valid code point for a character:
a negative number, a surrogate (`0xD800` to `0xDFFF`), or a number above `0x10FFFF`.
An empty Array gives the empty String.
Raises an error if `code_points` is not an Array, or if any of its elements is not an Int.

```frost
string.from_code_points([72, 105, 233])
#= {result: 'Hi\u{e9}'}
```

```frost
string.from_code_points([72, -1])
#= {result: null}
```

[`to_code_points`] converts the other way.
[`std.encoding.from_ints`] makes Bytes from Ints, one for each octet, instead.

## Testing text

### `is_empty`

Tests whether a String or Bytes is empty.

```frost illustrative
string.is_empty(text)
```

Returns `true` if `text` has no characters, or no octets for Bytes.
Raises an error if `text` is neither a String nor Bytes.

```frost
[string.is_empty(''), string.is_empty(' ')]
#= {result: [true, false]}
```

### `is_ascii`

Tests whether every character of a String is ASCII.

```frost illustrative
string.is_ascii(text)
```

ASCII characters are those with code points from 0 to 127.
Unlike [`is_digit`] and the tests after it, `is_ascii` returns `true` for the empty String.
Raises an error if `text` is not a String.

```frost
[string.is_ascii('cafe'), string.is_ascii('caf\u{e9}')]
#= {result: [true, false]}
```

### `is_digit`

Tests whether a String holds only the digits `0` to `9`.

```frost illustrative
string.is_digit(text)
```

Returns `true` if `text` has at least one character, and every character is one of the ASCII digits `0` to `9`.
A sign, a decimal point, and the digits of other scripts are not digits here.
Raises an error if `text` is not a String.

```frost
[string.is_digit('2024'), string.is_digit('-1'), string.is_digit('')]
#= {result: [true, false, false]}
```

[`global@to_int`] converts digits to an Int.

### `is_alpha`

Tests whether a String holds only letters.

```frost illustrative
string.is_alpha(text)
```

Returns `true` if `text` has at least one character, and every character is a letter.
A letter is any character Unicode counts as alphabetic, including accented and non-Latin letters.
An accent written as a separate combining character, as in `'e\u{301}'`, is not a letter.
Raises an error if `text` is not a String.

```frost
[string.is_alpha('caf\u{e9}'), string.is_alpha('route66')]
#= {result: [true, false]}
```

### `is_alphanumeric`

Tests whether a String holds only letters and numerals.

```frost illustrative
string.is_alphanumeric(text)
```

Returns `true` if `text` has at least one character, and every character is a letter or a numeral.
Letters are as for [`is_alpha`].
A numeral is any character Unicode counts as numeric, including the digits of other scripts and fractions such as one half.
Raises an error if `text` is not a String.

```frost
[string.is_alphanumeric('route66'), string.is_alphanumeric('snake_case')]
#= {result: [true, false]}
```

### `is_whitespace`

Tests whether a String holds only whitespace.

```frost illustrative
string.is_whitespace(text)
```

Returns `true` if `text` has at least one character, and every character is whitespace:
a space, a tab, a line break, or any other character Unicode counts as whitespace, such as the no-break space.
These are the characters [`global@trim`] removes.
Raises an error if `text` is not a String.

```frost
[string.is_whitespace(' \t\n'), string.is_whitespace(' x ')]
#= {result: [true, false]}
```

### `is_uppercase`

Tests whether a String has letters with case and all of them are uppercase.

```frost illustrative
string.is_uppercase(text)
```

Returns `true` if `text` has at least one character with case, and every character with case is uppercase.
Characters without case, such as digits, punctuation, spaces, and Chinese characters, are ignored.
A title-case character, such as `'\u{1c5}'`, counts as neither uppercase nor lowercase.
Raises an error if `text` is not a String.

```frost
[string.is_uppercase('ABC 123!'), string.is_uppercase('AbC'), string.is_uppercase('123')]
#= {result: [true, false, false]}
```

[`global@to_upper`] converts a String to uppercase.

### `is_lowercase`

Tests whether a String has letters with case and all of them are lowercase.

```frost illustrative
string.is_lowercase(text)
```

Returns `true` if `text` has at least one character with case, and every character with case is lowercase.
Characters without case are ignored, as for [`is_uppercase`].
Raises an error if `text` is not a String.

```frost
[string.is_lowercase('abc 123!'), string.is_lowercase('aBc'), string.is_lowercase('123')]
#= {result: [true, false, false]}
```

[`global@to_lower`] converts a String to lowercase.

## Padding

These functions add a fill character to a String until it is a given number of characters long.

### `pad_left`

Pads a String on the left to a width.

```frost illustrative
string.pad_left(text, width)
string.pad_left(text, width, fill)
```

Adds `fill` to the left of `text` until it is `width` characters long.
`fill` is a one-character String; it defaults to a space.
A `text` that is already `width` characters long or longer is returned unchanged.
The width counts characters, not how wide they look on screen.
Raises an error if `text` is not a String, if `width` is negative or not an Int,
or if `fill` is given but is not a String of exactly one character (even when no padding is needed).

```frost
'42' @ string.pad_left(5)
#= {result: '   42'}
```

```frost
'7' @ string.pad_left(3, '0')
#= {result: '007'}
```

### `pad_right`

Pads a String on the right to a width.

```frost illustrative
string.pad_right(text, width)
string.pad_right(text, width, fill)
```

Adds `fill`, or a space if it is left out, to the right of `text` until it is `width` characters long.
The arguments and errors are as for [`pad_left`].

```frost
'hi' @ string.pad_right(5, '.')
#= {result: 'hi...'}
```

Padding on the right lines up columns of text:

```frost
def menu = [
    {item: 'apple', price: 3},
    {item: 'fig', price: 12},
    {item: 'banana', price: 5},
]

menu @ map(fn row -> $'${row.item @ string.pad_right(8, '.')}${row.price}')
#= {result: ['apple...3', 'fig.....12', 'banana..5']}
```

### `center`

Pads a String on both sides to a width, centering it.

```frost illustrative
string.center(text, width)
string.center(text, width, fill)
```

Adds `fill`, or a space if it is left out, to both sides of `text` until it is `width` characters long.
When the padding cannot be split evenly, the extra fill character goes on the right.
The arguments and errors are as for [`pad_left`].

```frost
'hi' @ string.center(6, '-')
#= {result: '--hi--'}
```

```frost
'hi' @ string.center(5, '-')
#= {result: '-hi--'}
```

## Readers and writers in memory

A reader made by [`reader`] reads a String or Bytes held in memory, and a writer made by [`writer`] collects what is written to it.
They offer the same reading and writing functions as the standard streams of [`std.os`] and the files that [`std.fs.open_read`] and [`std.fs.open_write`] open,
so code written to read or write a stream can work on text in memory instead.

Each is a Map of functions, called with field access: for a reader `input`, `input.read_line()` reads a line.
A reader or writer has a position, which its functions move:
each read continues where the last one ended, and each write goes where the last one ended.
Unlike a position in a String, this position counts octets of the UTF-8 encoding, from the start, beginning at 0.

### `reader`

Makes a reader over a String or Bytes.

```frost illustrative
string.reader(text)
```

Returns a `buffer_reader` positioned at the start of `text`.
A String is read as its UTF-8 encoding.
Both the functions that read text and those that read Bytes work on either kind of `text`.
Raises an error if `text` is neither a String nor Bytes.

```frost
def input = string.reader('first\nsecond')

[input.read_line(), input.read_line(), input.read_line()]
#= {result: ['first', 'second', null]}
```

### `writer`

Makes a writer that keeps what is written to it.

```frost illustrative
string.writer()
```

Returns an empty `buffer_writer`.
Its functions `get` and `get_bytes` return what has been written.

```frost
def output = string.writer()

output.writeln('one')
output.writeln('two')
output.get()
#= {result: 'one\ntwo\n'}
```

### `buffer_reader` {.type}

A reader over a String or Bytes in memory, made by [`reader`].

It has the reading functions of a file's [`std.fs.reader`], which documents them in full, and it needs no closing.

#### `buffer_reader.read_line`

Reads the next line, as a String without its line ending.

```frost illustrative
buffer_reader.read_line()
```

See [`std.fs.reader.read_line`].

#### `buffer_reader.read_one`

Reads the next character, as a String.

```frost illustrative
buffer_reader.read_one()
```

See [`std.fs.reader.read_one`].

#### `buffer_reader.read_bytes`

Reads up to `count` octets, as Bytes.

```frost illustrative
buffer_reader.read_bytes(count)
```

See [`std.fs.reader.read_bytes`].

#### `buffer_reader.read_rest`

Reads everything left, as a String.

```frost illustrative
buffer_reader.read_rest()
```

See [`std.fs.reader.read_rest`].

#### `buffer_reader.read_rest_bytes`

Reads everything left, as Bytes.

```frost illustrative
buffer_reader.read_rest_bytes()
```

See [`std.fs.reader.read_rest_bytes`].

#### `buffer_reader.eof`

Tests whether there is nothing left to read.

```frost illustrative
buffer_reader.eof()
```

See [`std.fs.reader.eof`].

#### `buffer_reader.tell`

Returns the reader's position, in octets from the start.

```frost illustrative
buffer_reader.tell()
```

See [`std.fs.reader.tell`].

#### `buffer_reader.seek`

Moves the reader to a position, in octets from the start.

```frost illustrative
buffer_reader.seek(position)
```

See [`std.fs.reader.seek`].

### `buffer_writer` {.type}

A writer that keeps what is written to it in memory, made by [`writer`].

Its `write`, `writeln`, `tell`, and `seek` are those of a file's [`std.fs.writer`], which documents them in full.
Writes take effect at once, so it needs no flushing or closing.
[`buffer_writer.get`] and [`buffer_writer.get_bytes`] return what it holds.

#### `buffer_writer.write`

Writes a String or Bytes.

```frost illustrative
buffer_writer.write(text)
```

See [`std.fs.writer.write`].

#### `buffer_writer.writeln`

Writes a String or Bytes, then a line ending, `\n`.

```frost illustrative
buffer_writer.writeln(text)
```

See [`std.fs.writer.writeln`].

#### `buffer_writer.get`

Returns everything written, as a String.

```frost illustrative
buffer_writer.get()
```

The writer's position does not matter: the result is the whole content.
Returns the empty String if nothing has been written.
Raises an error if the content is not valid UTF-8.
That can happen when Bytes have been written, or when a write after a `seek` lands in the middle of a character;
use `get_bytes` for such content.

#### `buffer_writer.get_bytes`

Returns everything written, as Bytes.

```frost illustrative
buffer_writer.get_bytes()
```

```frost
def output = string.writer()

output.write('a')
output.write(x'ff')
output.get_bytes()
#= {result: x'61ff'}
```

#### `buffer_writer.tell`

Returns the writer's position, in octets from the start.

```frost illustrative
buffer_writer.tell()
```

See [`std.fs.writer.tell`].

#### `buffer_writer.seek`

Moves the writer to a position, in octets from the start, where the next write goes.

```frost illustrative
buffer_writer.seek(position)
```

See [`std.fs.writer.seek`].
