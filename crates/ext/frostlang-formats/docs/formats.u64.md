# ext.formats.u64

The `ext.formats.u64` module handles unsigned 64-bit integers, which CBOR and MessagePack data can hold.
Such an integer decodes to an Int if it is at most `9223372036854775807`, the greatest Int,
and to a [`Uint64`], an Opaque, if it is greater.

```frost illustrative
def u64 = import('ext.formats.u64')
```

The module comes with [`cbor`] and [`msgpack`].
[`u64.from_string`] makes an unsigned integer from text;
[`u64.to_string`] and [`u64.to_float`] read one,
and also take a non-negative Int, so a script can handle every unsigned integer the same way.

In MessagePack, `cf` marks an unsigned 64-bit integer.
Here one is too large for an Int and one is not:

```frost
def msgpack = import('ext.formats.msgpack')

def big = msgpack.decode(x'cfffffffffffffffff')
def small = msgpack.decode(x'cf000000000000002a')

[u64.to_string(big), u64.to_string(small)]
#= {result: ['18446744073709551615', '42']}
```

## `u64.from_string`

Reads an unsigned integer from its decimal text.

```frost signature
u64.from_string(text)
```

`text` is decimal digits, with an optional leading `+`.
The result is an Int if the integer is at most the greatest Int, and a [`Uint64`] if it is greater.
Returns `null` if `text` is not such a number,
or if it is greater than `18446744073709551615`, the greatest unsigned 64-bit integer.
Raises an error if `text` is not a String.

A leading `+` or leading zeros change nothing:

```frost
['+42', '0042'] @ map(u64.from_string)
#= {result: [42, 42]}
```

Negative text, and text beyond the 64-bit range, give `null`:

```frost
['42', '-1', '18446744073709551616'] @ map(u64.from_string)
#= {result: [42, null, null]}
```

## `u64.to_string`

Returns the decimal text of an unsigned integer.

```frost signature
u64.to_string(integer)
```

`integer` is a non-negative Int or a [`Uint64`].
Raises an error if it is anything else.

[`global@to_string`] returns `<Uint64: ...>` for a `Uint64`; this function returns the digits alone:

```frost
def big = u64.from_string('18446744073709551615')

[to_string(big), u64.to_string(big)]
#= {result: ['<Uint64: 18446744073709551615>', '18446744073709551615']}
```

## `u64.to_float`

Returns the Float nearest an unsigned integer.

```frost signature
u64.to_float(integer)
```

`integer` is a non-negative Int or a [`Uint64`].
Raises an error if it is anything else.

Above `9007199254740992`, not every integer has an exact Float, so the result may differ from the integer.
The greatest unsigned 64-bit integer becomes `18446744073709551616.0`:

```frost
u64.to_float(u64.from_string('18446744073709551615'))
#= {result: 18446744073709551616.0}
```

## `Uint64` {.type}

An Opaque holding an unsigned integer too large for an Int: from `9223372036854775808` to `18446744073709551615`.

[`u64.from_string`] makes one, and decoding CBOR or MessagePack data gives one.
Those two formats encode it back; the others raise an error on it.
Arithmetic, ordering, and functions that take numbers raise an error on it;
read it with [`u64.to_string`] or [`u64.to_float`].

Two are equal when they hold the same integer:

```frost
def greatest = u64.from_string('18446744073709551615')

[
    greatest == u64.from_string('18446744073709551615'),
    greatest == u64.from_string('18446744073709551614'),
]
#= {result: [true, false]}
```
