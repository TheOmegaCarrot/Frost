# std.bits

The `std.bits` module works with an Int as a row of 64 bits rather than as a number.
It has bitwise logic, shifts and rotations, bit counts, and arithmetic that wraps around instead of raising an error on overflow.
Frost has no bitwise operators ([`lang.operators`]); these functions take their place.

```frost illustrative
def bits = import('std.bits')
```

The bits of an Int are numbered from 0, the lowest, to 63, the highest.
Bit 63 is the sign bit: it is set in every negative Int and in no other.
Negative Ints use two's complement, so `-1` has all 64 bits set.
A binary or hexadecimal literal, such as `0b1010` or `0xff`, is a handy way to write a pattern of bits.
[`lang.types.numbers`] covers Int literals and the Int range.
To write an Int in binary or hexadecimal, use [`std.encoding.fmt_int`].
It writes a negative Int with a minus sign, not as its 64 bits.

Every function takes Ints, except [`float_to_bits`], which takes a Float.
An argument of any other type raises an error.

## Bitwise logic

These functions combine or flip bits one position at a time: each bit of the result depends only on the bits at the same position in the arguments.

### `band`

Combines Ints bit by bit, keeping the bits set in all of them (bitwise "and").

```frost signature
bits.band(a, b, ...more)
```

```frost
bits.band(0b1110, 0b0111, 0b0110)
#= {result: 6}
```

### `bor`

Combines Ints bit by bit, keeping the bits set in any of them (bitwise "or").

```frost signature
bits.bor(a, b, ...more)
```

### `bxor`

Combines two Ints bit by bit, keeping the bits where they differ (bitwise "exclusive or").

```frost signature
bits.bxor(a, b)
```

Unlike [`band`] and [`bor`], `bxor` takes exactly two Ints.

### `bnot`

Flips every bit of an Int (bitwise "not").

```frost signature
bits.bnot(int)
```

In two's complement, flipping every bit gives `-int - 1`.

## Shifts and rotations

These functions move the bits of an Int toward the high end (bit 63) or the low end (bit 0) by `count` positions.
A shift drops the bits that move past either end, and a rotation brings them back in at the other end.

### `shift_left`

Shifts the bits of an Int toward the high end by `count` positions, filling the low end with zeros.

```frost signature
bits.shift_left(int, count)
```

Bits shifted past bit 63 are dropped, so `shift_left` never raises an overflow error.
A set bit shifted into bit 63 makes the result negative:

```frost
bits.shift_left(1, 63)
#= {result: -9223372036854775808}
```

Raises an error if `count` is outside 0 to 63.

### `shift_right_arithmetic`

Shifts the bits of an Int toward the low end by `count` positions, filling the high end with copies of the sign bit.

```frost signature
bits.shift_right_arithmetic(int, count)
```

The result is the Int divided by 2 to the power `count`, rounded down.
This differs from `/`, which rounds toward zero ([`lang.operators`]):

```frost
[bits.shift_right_arithmetic(-5, 1), -5 / 2]
#= {result: [-3, -2]}
```

Raises an error if `count` is outside 0 to 63.
[`shift_right_logical`] fills the high end with zeros instead.

### `shift_right_logical`

Shifts the bits of an Int toward the low end by `count` positions, filling the high end with zeros.

```frost signature
bits.shift_right_logical(int, count)
```

For zero or a positive Int, this is the same as [`shift_right_arithmetic`].
For a negative Int, the sign bit moves down like any other bit, so any `count` from 1 up gives a positive result:

```frost
[bits.shift_right_logical(-1, 60), bits.shift_right_arithmetic(-1, 60)]
#= {result: [15, -1]}
```

Raises an error if `count` is outside 0 to 63.

### `rotate_left`

Rotates the bits of an Int toward the high end by `count` positions: bits moved past bit 63 come back in at bit 0.

```frost signature
bits.rotate_left(int, count)
```

Raises an error if `count` is outside 0 to 63.
[`rotate_right`] rotates the other way.

### `rotate_right`

Rotates the bits of an Int toward the low end by `count` positions: bits moved past bit 0 come back in at bit 63.

```frost signature
bits.rotate_right(int, count)
```

Raises an error if `count` is outside 0 to 63.
[`rotate_left`] rotates the other way.

## Counting bits

### `popcount`

Counts the bits that are set in an Int.

```frost signature
bits.popcount(int)
```

A negative Int counts its sign bit too:

```frost
bits.popcount(-1)
#= {result: 64}
```

### `leading_zeros`

Counts the zero bits at the high end of an Int, from bit 63 down to the highest set bit.

```frost signature
bits.leading_zeros(int)
```

It is 0 for a negative Int and 64 for `0`.

### `trailing_zeros`

Counts the zero bits at the low end of an Int, from bit 0 up to the lowest set bit.

```frost signature
bits.trailing_zeros(int)
```

It is 64 for `0`.

## Byte order

### `swap_bytes`

Reverses the order of the eight octets (8-bit groups) of an Int.

```frost signature
bits.swap_bytes(int)
```

This converts a number between big-endian and little-endian byte order.

## Wrapping arithmetic

Int arithmetic raises an error when its result is outside the Int range ([`lang.types.numbers`]).
These functions wrap around instead: the result is the lowest 64 bits of the exact result, read as an Int.
This suits hashes, checksums, and other calculations made modulo 2 to the power 64.

### `wrapping_add`

Adds two Ints, wrapping around on overflow.

```frost signature
bits.wrapping_add(a, b)
```

```frost
bits.wrapping_add(9223372036854775807, 1)
#= {result: -9223372036854775808}
```

### `wrapping_sub`

Subtracts `b` from `a`, wrapping around on overflow.

```frost signature
bits.wrapping_sub(a, b)
```

### `wrapping_mul`

Multiplies two Ints, wrapping around on overflow.

```frost signature
bits.wrapping_mul(a, b)
```

```frost
bits.wrapping_mul(9223372036854775807, 2)
#= {result: -2}
```

### `wrapping_neg`

Negates an Int, wrapping around on overflow.

```frost signature
bits.wrapping_neg(int)
```

Only the least Int, `-9223372036854775808`, overflows: it has no positive counterpart, so it negates to itself:

```frost
bits.wrapping_neg(-9223372036854775808)
#= {result: -9223372036854775808}
```

## A Float's bits

### `float_to_bits`

Returns the bits of a Float's IEEE 754 binary64 encoding, as an Int.

```frost signature
bits.float_to_bits(float)
```

The Float's sign bit is bit 63, so a negative Float gives a negative Int.
`0.0` and `-0.0` differ only in that bit:

```frost
[bits.float_to_bits(0.0), bits.float_to_bits(-0.0)]
#= {result: [0, -9223372036854775808]}
```

An Int raises an error; convert it with [`global@to_float`] first.
[`float_from_bits`] does the reverse.

### `float_from_bits`

Reads an Int as the bits of an IEEE 754 binary64 encoding, and returns the Float it encodes.

```frost signature
bits.float_from_bits(int)
```

It turns the result of [`float_to_bits`] back into the same Float, `-0.0` included.
Frost's Floats are always finite ([`lang.types.numbers`]), so it returns `null` for the encoding of a NaN or an infinity:

```frost
bits.float_from_bits(0x7ff0_0000_0000_0000)
#= {result: null}
```
