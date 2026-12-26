# ext.formats

The `ext.formats` extension turns values into data formats and back: JSON, YAML, TOML, CBOR, and MessagePack.
It is for reading and writing configuration and data files, and for exchanging data with other programs.
The `frost` command installs it, as it does every first-party extension.
Another host may install it with only some of the formats; using a format the host left out raises an error.

A script imports a format by its own path:

```frost illustrative
def json = import('ext.formats.json')
```

The formats are:

| Module | Format | Data |
|---|---|---|
| [`json`] | JSON | String |
| [`yaml`] | YAML | String |
| [`toml`] | TOML | String |
| [`cbor`] | CBOR | Bytes |
| [`msgpack`] | MessagePack | Bytes |

CBOR and MessagePack can hold unsigned integers too large for an Int; the [`u64`] module handles those.

## Encoding and decoding

Every format's module has the same two functions:

- `encode(value)` returns `value` in the format: a String for a text format, Bytes for a binary one.
  [`json.encode`] and [`toml.encode`] also take a Map of options after the value.
- `decode(data)` reads a value from data in the format: a String for a text format, Bytes for a binary one.

Decoding what `encode` returns gives a value equal to the one encoded:

```frost
def json = import('ext.formats.json')
def order = {id: 7, items: ['tea', 'scones'], paid: true}

json.decode(json.encode(order)) == order
#= {result: true}
```

Going the other way, decoding and then encoding keeps the data but not its formatting:
spacing, comments, and the order of a Map's keys may change.
In some formats, a few unusual values come back changed, either way.

`encode` raises an error if:

- the value holds something the format has no form for, such as a Function in any format, or Bytes in JSON;
- the format does not allow the value at the top level, as TOML allows only a Map there;
- a String, Bytes, Array, or Map in the value is longer than the format can write,
  or Arrays and Maps nest deeper than the format allows.

`decode` raises an error if the data is not valid in the format,
or holds something a Frost value cannot, such as a Map with a key given twice.

Bytes have no JSON form:

```frost
def json = import('ext.formats.json')
json.encode({name: 'Ada', photo: x'ffd8ff'})
#= {raises: 'cannot encode'}
```

## Values without a Frost type

Some formats hold values that no Frost type can.
Decoding gives an [Opaque](frost:lang.types) for each, and encoding it in that format writes the value back:

- NaN and the infinities are a [`std.math.SpecialFloat`], in every format but JSON, which has no form for them.
- An unsigned integer too large for an Int is a [`type@Uint64`], in CBOR and MessagePack.
- A TOML date or time is a [`type@TomlDatetime`], the Opaque [`toml.datetime`] makes.
