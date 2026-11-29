# Uuid

The `ext.uuid` module makes unique IDs and reads them: UUIDs, as RFC 9562 defines them, and ULIDs.
It is an extension, which a host installs; the `frost` command installs every first-party extension.

```frost illustrative
def uuid = import('ext.uuid')
```

Both kinds of ID are 128 bits, written as text or held as 16 Bytes.
The functions that make an ID return its text.
[`to_bytes`] converts a UUID's text to its Bytes, and [`to_string`] converts the Bytes back to text.
[`ulid.to_bytes`] and [`ulid.to_string`] do the same for ULIDs.
[`version`], [`timestamp`], and [`ulid.timestamp`] take an ID in either form.

If an argument has the right type but does not hold an ID (text that does not spell one, or Bytes that are not 16 long), the function returns `null`:

```frost
uuid.to_bytes('not a uuid')
#= {result: null}
```

An argument of the wrong type raises an error.

A time read from an ID is in Int microseconds since the Unix epoch, as [`std.os.now`] gives the current time ([`std.time`] converts to other units).
The time has millisecond precision, so the microseconds are always a multiple of 1000.

## UUIDs

A UUID's canonical text is 36 characters: 32 lowercase hex digits in groups of 8, 4, 4, 4, and 12, joined by hyphens, as in `'919108f7-52d1-4320-9bac-f847db4148a8'`.
A version 4 UUID is random.
A version 7 UUID begins with its creation time, read from the system clock.
So v7 UUIDs sort by creation time, and [`timestamp`] reads the time back.

### `v4`

Returns a new random UUID of version 4, as canonical text.

```frost illustrative
uuid.v4()
```

Two v4 UUIDs are practically never equal.

### `v7`

Returns a new version 7 UUID for the current time, as canonical text.

```frost illustrative
uuid.v7()
```

Within one run of the host, across all its scripts, each v7 UUID is greater than the one made before it, compared as Strings.
This holds even within one millisecond:

```frost
uuid.v7() < uuid.v7()
#= {result: true}
```

### `to_bytes`

Reads a UUID from a String and returns its 16 Bytes.

```frost illustrative
uuid.to_bytes(text)
```

`text` may be in any of these forms, and case does not matter:

- canonical text, `'017f22e2-79b0-7cc3-98c4-dc0c0c07398f'`
- the 32 hex digits alone, `'017f22e279b07cc398c4dc0c0c07398f'`
- canonical text in braces, `'{017f22e2-79b0-7cc3-98c4-dc0c0c07398f}'`
- canonical text after `urn:uuid:`, `'urn:uuid:017f22e2-79b0-7cc3-98c4-dc0c0c07398f'`

Any other text gives `null`.

```frost
uuid.to_bytes('{017F22E2-79B0-7CC3-98C4-DC0C0C07398F}')
#= {result: x'017f22e279b07cc398c4dc0c0c07398f'}
```

### `to_string`

Returns the canonical text of a UUID held as 16 Bytes.

```frost illustrative
uuid.to_string(bytes)
```

Any 16 Bytes convert, whatever their version.
Returns `null` if `bytes` is not 16 long.

```frost
uuid.to_string(x'017f22e279b07cc398c4dc0c0c07398f')
#= {result: '017f22e2-79b0-7cc3-98c4-dc0c0c07398f'}
```

### `version`

Returns the version of a UUID, an Int.

```frost illustrative
uuid.version(id)
```

`id` is a UUID as text, in any form [`to_bytes`] accepts, or as 16 Bytes.

A UUID has a version when its variant field marks it as an RFC 9562 UUID.
Every v4 and v7 UUID is one.
`version` then returns the number in its version field, from 0 to 15.
It returns `null` for any other UUID, such as the nil UUID (all zeros) or the max UUID (all ones), and for anything that is not a UUID.

```frost
[
    uuid.version('919108f7-52d1-4320-9bac-f847db4148a8'),
    uuid.version('00000000-0000-0000-0000-000000000000'),
]
#= {result: [4, null]}
```

### `timestamp`

Returns the time a version 7 UUID records, in Int microseconds since the Unix epoch.

```frost illustrative
uuid.timestamp(id)
```

`id` is a UUID as text, in any form [`to_bytes`] accepts, or as 16 Bytes.
Returns `null` for any other UUID, version 1 included, and for anything that is not a UUID.

```frost
uuid.timestamp('017f22e2-79b0-7cc3-98c4-dc0c0c07398f')
#= {result: 1645557742000000}
```

## ULIDs

A ULID begins with its creation time, read from the system clock, followed by 80 bits that make it unique.
Its canonical text is 26 characters of Crockford's base32 alphabet: the digits, and the uppercase letters except I, L, O, and U, as in `'01ARZ3NDEKTSV4RRFFQ69G5FAV'`.
ULIDs sort by creation time.

The ULID functions are under `uuid.ulid`, listed below as `ulid.new` and so on.
`ulid` can also be imported on its own:

```frost illustrative
def ulid = import('ext.uuid.ulid')
```

A UUID and a ULID are both 16 Bytes, so converting one to the other goes through Bytes.
A v7 UUID and a ULID keep their time in the same bits, so a v7 UUID converts to a ULID with the same time:

```frost
def bytes = uuid.to_bytes('017f22e2-79b0-7cc3-98c4-dc0c0c07398f')
def id = uuid.ulid.to_string(bytes)

[id, uuid.ulid.timestamp(id), uuid.timestamp(bytes)]
#= {result: ['01FWHE4YDGFK1SHH6W1G60EECF', 1645557742000000, 1645557742000000]}
```

### `ulid.new`

Returns a new ULID for the current time, as canonical text.

```frost illustrative
uuid.ulid.new()
```

Within one run of the host, across all its scripts, each ULID is greater than the one made before it, compared as Strings.
This holds even within one millisecond:

```frost
uuid.ulid.new() < uuid.ulid.new()
#= {result: true}
```

### `ulid.to_bytes`

Reads a ULID from a String and returns its 16 Bytes.

```frost illustrative
uuid.ulid.to_bytes(text)
```

`text` is 26 characters of the ULID alphabet, in either case, starting with a digit from `0` to `7` (a larger first digit would not fit in 128 bits).
Any other text gives `null`.

```frost
uuid.ulid.to_bytes('01arz3ndektsv4rrffq69g5fav')
#= {result: x'01563e3ab5d3d6764c61efb99302bd5b'}
```

### `ulid.to_string`

Returns the canonical text of a ULID held as 16 Bytes.

```frost illustrative
uuid.ulid.to_string(bytes)
```

Returns `null` if `bytes` is not 16 long.

```frost
uuid.ulid.to_string(x'01563e3ab5d3d6764c61efb99302bd5b')
#= {result: '01ARZ3NDEKTSV4RRFFQ69G5FAV'}
```

### `ulid.timestamp`

Returns the time a ULID records, in Int microseconds since the Unix epoch.

```frost illustrative
uuid.ulid.timestamp(id)
```

`id` is a ULID as text, in the form [`ulid.to_bytes`] accepts, or as 16 Bytes.
Any 16 Bytes give a time; it is a creation time only for the Bytes of a ULID or a v7 UUID.
Returns `null` for anything else.

```frost
uuid.ulid.timestamp('01ARZ3NDEKTSV4RRFFQ69G5FAV')
#= {result: 1469922850259000}
```
