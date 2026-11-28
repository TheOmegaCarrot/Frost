# Encoding

The `std.encoding` module converts values to and from encoded forms:
Ints in any base from 2 to 36, numbers with a fixed number of decimal places,
Bytes as Arrays of Ints, and the Base64, hex, and URL percent-encodings.

```frost illustrative
def encoding = import('std.encoding')
```

The Base64, hex, and URL functions and [`to_ints`] accept a String or Bytes.
A String is encoded as its UTF-8 octets.
A decoder or parser given input that does not decode returns `null` rather than raising an error,
as conversions do in general ([`lang.types`]).
An argument of the wrong type raises an error.

## Numbers as text

### `fmt_int`

Formats an Int as a String in a given base.

```frost illustrative
encoding.fmt_int(number, base)
```

Digits past 9 are the lowercase letters `a` to `z`.
A negative number starts with `-`.
No prefix such as `0x` is added.
Raises an error if `base` is outside 2 to 36.

```frost
encoding.fmt_int(255, 16)
#= {result: 'ff'}
```

```frost
encoding.fmt_int(-10, 2)
#= {result: '-1010'}
```

[`parse_int`] does the reverse.
For base 10, [`global@to_string`] gives the same text.

### `parse_int`

Parses an Int from a String in a given base.

```frost illustrative
encoding.parse_int(text, base)
```

`text` is a String of digits in base `base`.
It may start with `+` or `-`, and its letters may be upper- or lowercase.
Nothing else is allowed in `text`: no spaces, no `_` between digits, and no prefix such as `0x`.
Returns the Int, or `null` if `text` is not a valid number in that base or does not fit in an Int.
An empty String gives `null`.
Raises an error if `base` is outside 2 to 36, or if `text` is not a String.

```frost
encoding.parse_int('ff', 16)
#= {result: 255}
```

```frost
encoding.parse_int('-101', 2)
#= {result: -5}
```

```frost
encoding.parse_int('0x10', 16)
#= {result: null}
```

[`fmt_int`] does the reverse.
For decimal text, [`global@to_int`] also works.

### `fmt_fixed`

Formats a number as a String with a fixed number of decimal places.

```frost illustrative
encoding.fmt_fixed(number, places)
```

`number` is an Int or a Float, and `places` is an Int.
The result has exactly `places` digits after the decimal point, adding zeros as needed,
and has no decimal point when `places` is 0.
It never uses scientific notation.
Raises an error if `places` is outside 0 to 65535.

```frost
encoding.fmt_fixed(3.14159, 2)
#= {result: '3.14'}
```

```frost
[encoding.fmt_fixed(1.5, 2), encoding.fmt_fixed(6, 2), encoding.fmt_fixed(2.7, 0)]
#= {result: ['1.50', '6.00', '3']}
```

An Int is written exactly.
A Float is rounded using its exact binary value, not the decimal number written in the script.
A value exactly halfway between two results rounds to the even digit.
The Float written `2.675` holds a value just below 2.675, so it rounds down;
`0.125` is held exactly, so it is halfway and rounds to the even `2`
([`lang.types.numbers`]):

```frost
[encoding.fmt_fixed(2.675, 2), encoding.fmt_fixed(0.125, 2)]
#= {result: ['2.67', '0.12']}
```

A result of zero never has a minus sign: `encoding.fmt_fixed(-0.001, 2)` is `'0.00'`.

To round a number and keep it a number, use [`std.math.round`].

## Octets as Ints

### `to_ints`

Lists the octets of a String or Bytes as Ints.

```frost illustrative
encoding.to_ints(text)
```

Returns an Array with one Int from 0 to 255 for each octet.
A String gives its UTF-8 octets, so a character outside ASCII gives more than one Int.
An empty String or empty Bytes gives an empty Array.

```frost
encoding.to_ints('ABC')
#= {result: [65, 66, 67]}
```

The character `'\u{e9}'` (e with an acute accent) is two octets in UTF-8:

```frost
encoding.to_ints('\u{e9}')
#= {result: [195, 169]}
```

[`from_ints`] does the reverse.
[`std.string.to_code_points`] gives one Int for each character instead.

### `from_ints`

Makes Bytes from an Array of Ints.

```frost illustrative
encoding.from_ints(ints)
```

Each element of `ints` is one octet, an Int from 0 to 255.
Returns the Bytes, or `null` if any element is outside 0 to 255.
An empty Array gives empty Bytes.
Raises an error if `ints` is not an Array, or if any of its elements is not an Int.

```frost
encoding.from_ints([72, 105])
#= {result: x'4869'}
```

```frost
encoding.from_ints([72, 256])
#= {result: null}
```

To read the Bytes as text, use [`global@from_utf8`]:

```frost
encoding.from_ints([72, 105]) @ from_utf8()
#= {result: 'Hi'}
```

[`to_ints`] does the reverse.
[`std.string.from_code_points`] makes a String from code points instead.

## Base64

### `b64.encode`

Encodes a String or Bytes in Base64.

```frost illustrative
encoding.b64.encode(text)
```

Returns a String in the standard alphabet of [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648):
`A` to `Z`, `a` to `z`, `0` to `9`, `+`, and `/`.
The result is padded with `=` to a multiple of four characters.

```frost
encoding.b64.encode('Hello')
#= {result: 'SGVsbG8='}
```

[`b64.decode`] does the reverse.
For text that goes in a URL or a file name, use [`b64.urlencode`].

### `b64.decode`

Decodes standard Base64 text into Bytes.

```frost illustrative
encoding.b64.decode(text)
```

`text` is a String or Bytes.
Returns the Bytes, or `null` if `text` is not Base64 as [`b64.encode`] writes it:
for example, if it lacks its `=` padding, or holds spaces, line breaks, `-`, or `_`.

```frost
encoding.b64.decode('SGVsbG8=')
#= {result: x'48656c6c6f'}
```

To read the Bytes as text, use [`global@from_utf8`]:

```frost
encoding.b64.decode('SGVsbG8=') @ from_utf8()
#= {result: 'Hello'}
```

Without its padding, the text does not decode:

```frost
encoding.b64.decode('SGVsbG8')
#= {result: null}
```

Base64 split across lines, as in PEM files and email, decodes once its lines are joined
with [`global@lines`] and [`global@join`]:

```frost
def wrapped = 'SGVsbG8g\nd29ybGQ='

encoding.b64.decode(lines(wrapped) @ join(''))
#= {result: x'48656c6c6f20776f726c64'}
```

### `b64.urlencode`

Encodes a String or Bytes in URL-safe Base64.

```frost illustrative
encoding.b64.urlencode(text)
```

Like [`b64.encode`], but uses the URL- and filename-safe alphabet of
[RFC 4648](https://www.rfc-editor.org/rfc/rfc4648),
which has `-` and `_` in place of `+` and `/`.

```frost
[encoding.b64.encode(x'fbff'), encoding.b64.urlencode(x'fbff')]
#= {result: ['+/8=', '-_8=']}
```

URLs and tokens often leave out the `=` padding.
To leave it out, remove the `=` characters with [`global@replace`]:

```frost
encoding.b64.urlencode('hi') @ replace('=', '')
#= {result: 'aGk'}
```

[`b64.urldecode`] does the reverse.

### `b64.urldecode`

Decodes URL-safe Base64 text into Bytes.

```frost illustrative
encoding.b64.urldecode(text)
```

Like [`b64.decode`], but for the alphabet [`b64.urlencode`] uses.
Returns the Bytes, or `null` if `text` is not Base64 as [`b64.urlencode`] writes it:
for example, if it lacks its `=` padding, or holds `+` or `/`.

```frost
encoding.b64.urldecode('-_8=')
#= {result: x'fbff'}
```

To decode text without its padding, first add `=` until its length is a multiple of four,
here with [`global@tile`]:

```frost
defn add_padding(token) -> token + tile('=', (4 - len(token) % 4) % 4)

encoding.b64.urldecode(add_padding('aGk')) @ from_utf8()
#= {result: 'hi'}
```

## Hex

### `hex.encode`

Encodes a String or Bytes as hex.

```frost illustrative
encoding.hex.encode(text)
```

Returns a String with two lowercase hex digits for each octet.

```frost
encoding.hex.encode('Hi')
#= {result: '4869'}
```

[`hex.decode`] does the reverse.

### `hex.decode`

Decodes hex text into Bytes.

```frost illustrative
encoding.hex.decode(text)
```

`text` is a String or Bytes holding two hex digits (upper- or lowercase) for each octet.
Returns the Bytes, or `null` if `text` has an odd number of characters
or holds anything other than hex digits, such as a space or a `0x` prefix.

```frost
encoding.hex.decode('4A6b')
#= {result: x'4a6b'}
```

```frost
encoding.hex.decode('486')
#= {result: null}
```

## URL encoding

### `url.encode`

Percent-encodes a String or Bytes for use in a URL.

```frost illustrative
encoding.url.encode(text)
```

The letters `A` to `Z` and `a` to `z`, the digits, and `-`, `.`, `_`, and `~` are kept as they are.
These are the unreserved characters of [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986).
Every other octet becomes `%` and two uppercase hex digits,
so a character outside ASCII becomes one escape for each of its UTF-8 octets.
Returns a String.

```frost
encoding.url.encode('hello world')
#= {result: 'hello%20world'}
```

It also escapes `/`, `?`, `&`, and `=`, so it suits one part of a URL, such as a query value, not a whole URL:

```frost
encoding.url.encode('a/b?c=d&e')
#= {result: 'a%2Fb%3Fc%3Dd%26e'}
```

[`url.decode`] does the reverse.

### `url.decode`

Decodes percent-encoded text into a String.

```frost illustrative
encoding.url.decode(text)
```

Each `%` followed by two hex digits (upper- or lowercase) becomes that octet.
Every other character is kept as it is, and a `+` stays a `+`, not a space.
Returns a String, or `null` if a `%` is not followed by two hex digits,
or if the decoded octets are not valid UTF-8.

```frost
encoding.url.decode('hello%20world')
#= {result: 'hello world'}
```

```frost
encoding.url.decode('%C3%A9')
#= {result: '\u{e9}'}
```

```frost
encoding.url.decode('100%')
#= {result: null}
```

In HTML form data, a `+` stands for a space.
To decode form data, first replace each `+` with a space, using [`global@replace`]:

```frost
def form_value = 'tea+%26+cake'

encoding.url.decode(form_value @ replace('+', ' '))
#= {result: 'tea & cake'}
```
