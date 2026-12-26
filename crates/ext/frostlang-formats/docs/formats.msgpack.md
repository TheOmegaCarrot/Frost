# ext.formats.msgpack

The `msgpack` module of [`ext.formats`] encodes values as [MessagePack](https://msgpack.org/) data and decodes MessagePack data back into values.
MessagePack is a compact binary format for exchanging data.
[`msgpack.encode`] returns Bytes, and [`msgpack.decode`] takes Bytes.

```frost illustrative
def msgpack = import('ext.formats.msgpack')
```

Values of these types have a MessagePack form:

| Frost | MessagePack |
|---|---|
| Null | nil |
| Bool | a boolean |
| Int | an integer |
| Float | a 64-bit float |
| String | a string |
| Bytes | binary data |
| Array | an array |
| Map | a map |
| [`SpecialFloat`](frost:std.math.SpecialFloat) | a 64-bit float: NaN or an infinity |
| [`Uint64`] | an unsigned integer above the greatest Int |

Map keys keep their types, since every type a Map key can be has a MessagePack form ([`lang.types.collections`]).
Decoding what [`msgpack.encode`] returns always gives an equal value:

```frost
def user = {name: 'Ada', avatar: x'00ff', scores: {[1]: 'gold', [2]: 'silver'}}

msgpack.decode(msgpack.encode(user)) == user
#= {result: true}
```

## `msgpack.encode`

Encodes a value as MessagePack data.

```frost signature
msgpack.encode(value)
```

Returns Bytes.
Each Int takes the smallest integer form that holds it, and each Float is a 64-bit float.
A Map's entries are written in Map key order ([`lang.types.collections`]), so equal values always give the same Bytes.

```frost
msgpack.encode({id: 7, name: 'Ada'})
#= {result: x'82a2696407a46e616d65a3416461'}
```

Raises an error if `value` holds:

- a Function, or an Opaque with no MessagePack form;
- Arrays and Maps nested more than 127 levels deep;
- a String or Bytes longer than 4294967295 octets, or an Array or Map of more than 4294967295 elements or entries.

```frost
msgpack.encode({name: 'Ada', callback: fn x -> x})
#= {raises: 'cannot encode'}
```

[`msgpack.decode`] does the reverse.

## `msgpack.decode`

Decodes MessagePack data into a value.

```frost signature
msgpack.decode(data)
```

`data` is Bytes holding one MessagePack value.
Returns that value, with the types the table above gives.

```frost
msgpack.decode(x'82a2696407a46e616d65a3416461')
#= {result: {id: 7, name: 'Ada'}}
```

Decoding reads every size of integer, string, binary data, array, and map, and 32-bit floats as well as 64-bit ones.
A 32-bit float decodes to the Float or [`SpecialFloat`](frost:std.math.SpecialFloat) it equals.

A string decodes to a String if it is valid UTF-8, and to Bytes otherwise:

```frost
# a 2-octet string holding ff fe
msgpack.decode(x'a2fffe')
#= {result: x'fffe'}
```

Raises an error if `data` is not Bytes or is not valid MessagePack, or if it holds:

- anything after the value;
- an extension type, such as the standard timestamp;
- a map key that cannot be a Frost Map key, such as nil or NaN, or two keys that decode to the same Map key;
- arrays and maps nested more than 127 levels deep.

```frost
# 01 is a whole value, and 02 follows it
msgpack.decode(x'0102')
#= {raises: 'after the value'}
```

Encoding the result again gives data holding an equal value, but not always the same Bytes as `data`.
A 32-bit float, for example, encodes back as a 64-bit one:

```frost
# ca begins a 32-bit float, and cb a 64-bit one
msgpack.encode(msgpack.decode(x'ca3fc00000'))
#= {result: x'cb3ff8000000000000'}
```
