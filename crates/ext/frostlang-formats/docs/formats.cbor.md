# ext.formats.cbor

The `cbor` module of [`ext.formats`] encodes values as CBOR data and decodes CBOR data back into values.
CBOR, the Concise Binary Object Representation ([RFC 8949](https://www.rfc-editor.org/rfc/rfc8949)),
is a compact binary format for exchanging data.
CBOR data is held as Bytes.

```frost illustrative
def cbor = import('ext.formats.cbor')
```

These Frost values have a CBOR form:

| Frost | CBOR |
|---|---|
| Null | null |
| Bool | a boolean |
| Int | an integer |
| Float | a 64-bit float |
| String | a text string |
| Bytes | a byte string |
| Array | an array |
| Map | a map |
| [`SpecialFloat`](frost:std.math.SpecialFloat) | a 64-bit float (NaN or an infinity) |
| [`Uint64`] | an unsigned integer beyond the Int range |

Map keys keep their types, so an Int key decodes as an Int.
Decoding the result of [`cbor.encode`] gives back an equal value, here with Int keys:

```frost
def scores = {[1]: 'gold', [2]: 'silver'}

cbor.decode(cbor.encode(scores)) == scores
#= {result: true}
```

## `cbor.encode`

Encodes a value as CBOR data.

```frost signature
cbor.encode(value)
```

Returns Bytes.
Each Int is written in the shortest form that holds it, and a Map's entries in Map key order ([`lang.types.collections`]),
so equal values always give the same Bytes.

```frost
cbor.encode([1, 2, 3])
#= {result: x'83010203'}
```

Raises an error if `value` contains a Function, an Opaque other than a `SpecialFloat` or a `Uint64`,
or Arrays and Maps nested more than 127 deep.

[`cbor.decode`] does the reverse.

## `cbor.decode`

Decodes CBOR data into a value.

```frost signature
cbor.decode(data)
```

`data` is Bytes holding exactly one CBOR value.
Returns that value, with the Frost types in the table above:

```frost
cbor.decode(x'83010203')
#= {result: [1, 2, 3]}
```

Besides the forms in the table, `cbor.decode` accepts:

- 16-bit and 32-bit floats, as the Float or `SpecialFloat` they equal;
- strings, arrays, and maps in CBOR's streamed (indefinite-length) form;
- bignums (tags 2 and 3) whose byte string has a fixed length, as the integer they hold;
- the self-described CBOR tag (55799) at the start of the data, which it skips.

An integer greater than the greatest Int, up to 18446744073709551615 (2 to the power 64, minus 1),
decodes to a [`Uint64`].
[`u64.to_string`] gives its digits:

```frost
def u64 = import('ext.formats.u64')

cbor.decode(x'1bffffffffffffffff') @ u64.to_string()
#= {result: '18446744073709551615'}
```

Raises an error if `data` is not Bytes, is not valid CBOR, or has anything after the value.
Also raises an error if the value contains:

- an integer below the Int range, or above 18446744073709551615;
- any tag but those listed above;
- a simple value other than `false`, `true`, and `null`, such as `undefined`;
- text that is not valid UTF-8;
- a map key that cannot be a Frost Map key, such as null or NaN ([`lang.types.collections`]);
- the same map key twice;
- arrays and maps nested more than 127 deep.

A date and time (tag 1) is one such tag:

```frost
cbor.decode(x'c11a514b67b0')
#= {raises: 'tag'}
```
