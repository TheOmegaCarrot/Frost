# ext.formats.toml

The `ext.formats.toml` module reads and writes [TOML](https://toml.io) 1.1, a text format often used for configuration files.
It is part of the [`ext.formats`] extension:

```frost illustrative
def toml = import('ext.formats.toml')
```

[`toml.decode`] reads TOML text into a Map, and [`toml.encode`] writes a Map as TOML text:

```frost
def config = toml.decode('''
    [server]
    host = "localhost"
    port = 8080
    ''')

config.server.port
#= {result: 8080}
```

A TOML document is always a table, so it is always a Map in Frost.
Each TOML value has one Frost type, both when decoding and when encoding:

| Frost | TOML |
|---|---|
| Bool | a boolean |
| Int | an integer |
| Float | a float |
| [`type@std.math.SpecialFloat`] | `nan`, `inf`, or `-inf` |
| String | a string |
| Array | an array |
| Map with String keys | a table |
| [`TomlDatetime`] | a date, a time, or a datetime |

No other value has a TOML form, `null` included: where a key would hold `null`, leave the key out.
Arrays and Maps nest at most 81 deep, counting the document's own Map.

## `toml.decode`

Reads TOML text into a Map.

```frost signature
toml.decode(text)
```

Each TOML table becomes a Map, whether it is written as a `[table]` header, with dotted keys, or inline.
An array of tables, written with `[[name]]` headers, becomes an Array of Maps:

```frost
toml.decode('''
    name = "frost"
    tools.lint = true

    [[plugin]]
    name = "fmt"

    [[plugin]]
    name = "doc"
    ''')
#= {result: {name: 'frost', tools: {lint: true}, plugin: [{name: 'fmt'}, {name: 'doc'}]}}
```

A date or time becomes a [`TomlDatetime`], and `nan` or an infinity becomes a [`type@std.math.SpecialFloat`], as [`std.math.special_float`] makes:

```frost
def math = import('std.math')

def settings = toml.decode('''
    released = 1979-05-27
    limit = inf
    ''')

settings == {released: toml.datetime('1979-05-27'), limit: math.special_float('inf')}
#= {result: true}
```

Empty text gives an empty Map.
A byte order mark at the start of `text` is skipped.

Raises an error if `text`:

- is not a String, or is not valid TOML;
- holds an integer outside the Int range;
- nests Arrays and Maps more than 81 deep.

For instance, one past the largest Int:

```frost
toml.decode('id = 9223372036854775808')
#= {raises: 'Int range'}
```

## `toml.encode`

Writes a Map as TOML text.

```frost signature
toml.encode(document)
toml.encode(document, options)
```

`document` is a Map, and every value in it must have a TOML form, as the table above shows.
The text is laid out in this order:

1. The Map's plain values, in key order.
   A plain value is anything but a Map or a non-empty Array holding only Maps.
2. Each Map, as a `[name]` table, and each non-empty Array holding only Maps, as one `[[name]]` table per Map.
   They come in key order ([`lang.types.collections`]).
   Each table is laid out in the same way, and a table within it is named by its dotted path, such as `[server.tls]`.
   A `[name]` line is left out when its Map holds tables but no plain values: `{server: {tls: {on: true}}}` gives only `[server.tls]` and `on = true`.

A Map anywhere else, such as in an Array that also holds other values, is written inline.
Here `tags` and `title` come first, and the Map under `server` becomes a table:

```frost
toml.encode({
    title: 'Frost',
    server: {host: 'localhost', port: 8080},
    tags: ['fast', 'small'],
}) @ lines()
#= {result: ['tags = ["fast", "small"]', 'title = "Frost"', '', '[server]', 'host = "localhost"', 'port = 8080']}
```

`options` is a Map that may hold `pretty`, a Bool, `false` by default.
With `pretty: true`, an Array of two or more elements puts each element on a line of its own:

```frost
toml.encode({ports: [8001, 8002]}, {pretty: true})
#= {result: 'ports = [\n    8001,\n    8002,\n]\n'}
```

Decoding the text gives back the Map encoded, except that a NaN loses its sign.

Raises an error if:

- `document` is not a Map;
- `document` holds a value or a key with no TOML form;
- `document` nests Arrays and Maps more than 81 deep;
- `options` is not a Map, holds a key other than `pretty`, or holds a `pretty` that is not a Bool.

A `null` has no TOML form:

```frost
toml.encode({name: 'frost', license: null})
#= {raises: 'cannot encode'}
```

## `toml.datetime`

Parses the text of a TOML date, time, or datetime into a [`TomlDatetime`].

```frost signature
toml.datetime(text)
```

`text` may be any of the four kinds TOML has:

- an offset datetime, such as `'1979-05-27T07:32:00Z'` or `'1979-05-27T00:32:00-07:00'`;
- a local datetime, such as `'1979-05-27T07:32:00'`;
- a local date, such as `'1979-05-27'`;
- a local time, such as `'07:32:00'`.

A space may separate the date and the time, in place of the `T`.

This is how a script puts a date or time into a document for [`toml.encode`]:

```frost
toml.encode({released: toml.datetime('1979-05-27')})
#= {result: 'released = 1979-05-27\n'}
```

Returns `null` if `text` is not a valid TOML date, time, or datetime, such as a date on February 30.
Raises an error if `text` is not a String.

```frost
[toml.datetime('2030-02-30'), toml.datetime('noon')]
#= {result: [null, null]}
```

## `TomlDatetime` {.type}

An Opaque holding a TOML date, time, or datetime.

[`toml.decode`] gives one for each date or time in the text, and [`toml.encode`] writes it back as the same kind of TOML value.
[`toml.datetime`] makes one from its text.

As with any [Opaque](frost:lang.types), a script cannot read its parts, such as the year.
[`global@to_string`] gives `<TOML Datetime: text>`, where `text` is its TOML text,
with a `T` always between the date and the time:

```frost
to_string(toml.datetime('1979-05-27 07:32:00Z'))
#= {result: '<TOML Datetime: 1979-05-27T07:32:00Z>'}
```

Two are equal when they have the same TOML text, as `to_string` shows it.
So the same moment written with different offsets is not equal:

```frost
def utc = toml.datetime('1979-05-27T07:32:00Z')
def plus_one = toml.datetime('1979-05-27T08:32:00+01:00')

utc == plus_one
#= {result: false}
```
