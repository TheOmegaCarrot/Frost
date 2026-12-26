# ext.formats.json

The `ext.formats.json` module encodes values as JSON text and decodes JSON text back into values,
following [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259).
It is part of the [`ext.formats`] extension:

```frost illustrative
def json = import('ext.formats.json')
```

Each JSON value has one Frost type:

| Frost | JSON |
|---|---|
| Null | `null` |
| Bool | `true` or `false` |
| Int | a number with no fraction or exponent, such as `3` |
| Float | a number with a fraction or an exponent, such as `3.0` or `1e+300` |
| String | a string |
| Array | an array |
| Map with String keys | an object |

These have no JSON form: Bytes, Functions, Opaques (including the NaN and infinities of [`std.math.SpecialFloat`]),
and Maps with a key that is not a String.
Arrays and Maps nest at most 127 deep.

A whole Float such as `3.0` is still written with a fraction or an exponent,
so Ints and Floats keep their types through a round trip:

```frost
json.encode([3, 3.0]) @ json.decode()
#= {result: [3, 3.0]}
```

## `json.encode`

Encodes a value as JSON text.

```frost signature
json.encode(value)
json.encode(value, options)
```

Returns the JSON text as a String, compact by default: all on one line, with no added spaces.
Map entries are written in key order ([`lang.types.collections`]).

```frost
json.encode({name: 'Ada', born: 1815, languages: ['en', 'fr']})
#= {result: '{"born":1815,"languages":["en","fr"],"name":"Ada"}'}
```

A String is escaped only where JSON requires it: quotes, backslashes, and the control characters from U+0000 to U+001F.
Every other character, including those outside ASCII, is written as it is.

`options` is a Map that may hold:

- `pretty`: a Bool, `false` by default.
  When `true`, each element or entry goes on its own line, indented.
  An empty Array or Map stays `[]` or `{}`.
- `indent`: the number of spaces per level of pretty text, an Int from 0 to 16; 2 by default.
  It is allowed only with `pretty: true`.

```frost
json.encode({name: 'Ada', languages: ['en', 'fr']}, {pretty: true}) @ lines()
#= {result: ['{', '  "languages": [', '    "en",', '    "fr"', '  ],', '  "name": "Ada"', '}']}
```

Raises an error if `value` holds anything without a JSON form, or nests too deeply,
or if `options` holds any key or value other than those above.

To put Bytes in JSON, encode them as a String first, for example with [`std.encoding.b64.encode`]:

```frost
def encoding = import('std.encoding')

json.encode({id: 7, key: encoding.b64.encode(x'00ff')})
#= {result: '{"id":7,"key":"AP8="}'}
```

[`json.decode`] does the reverse.

## `json.decode`

Decodes JSON text into the value it holds.

```frost signature
json.decode(text)
```

`text` is a String holding one JSON value, with optional spaces, tabs, and line breaks before and after it.

```frost
json.decode('{"name": "Ada", "languages": ["en", "fr"], "height": 1.65}')
#= {result: {name: 'Ada', languages: ['en', 'fr'], height: 1.65}}
```

An object becomes a Map, so its entries are in key order, not the order of the text.

A number with no fraction or exponent is an Int, and any other number is a Float:

```frost
json.decode('[1, 1.0, 1e3]')
#= {result: [1, 1.0, 1000.0]}
```

An integer beyond the Int range becomes the nearest Float:

```frost
json.decode('9223372036854775808')
#= {result: 9223372036854775808.0}
```

A byte order mark at the start of `text` is skipped.

Raises an error if `text` is not one JSON value, or if it holds JSON that Frost cannot hold:

- a number too large for a Float, such as `1e400`;
- an escape of an unpaired surrogate, such as `"\ud800"`;
- an object with the same key twice, since a Map holds one value per key;
- arrays and objects nested too deeply.

```frost
json.decode('{"id": 1, "id": 2}')
#= {raises: 'duplicate'}
```

To decode JSON held in Bytes, convert them to a String first with [`global@from_utf8`].

[`json.encode`] does the reverse.
