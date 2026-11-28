# Bits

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

```
bits.band(a, b, ...more)
```

`band` takes two or more Ints.
It is often used with a mask, to keep some bits and clear the rest:

```frost
bits.band(0x1234, 0xff) == 0x34
#= {result: true}
```

### `bor`

Combines Ints bit by bit, keeping the bits set in any of them (bitwise "or").

```
bits.bor(a, b, ...more)
```

`bor` takes two or more Ints.
It is often used to combine flags:

```frost
bits.bor(0b0001, 0b0010, 0b1000) == 0b1011
#= {result: true}
```

### `bxor`

Combines two Ints bit by bit, keeping the bits where they differ (bitwise "exclusive or").

```frost illustrative
bits.bxor(a, b)
```

Unlike [`band`] and [`bor`], `bxor` takes exactly two Ints.

```frost
bits.bxor(0b1100, 0b1010) == 0b0110
#= {result: true}
```

### `bnot`

Flips every bit of an Int (bitwise "not").

```frost illustrative
bits.bnot(int)
```

In two's complement, flipping every bit gives `-int - 1`:

```frost
[bits.bnot(0), bits.bnot(5)]
#= {result: [-1, -6]}
```

## Shifts and rotations

These functions move the bits of an Int toward the high end (bit 63) or the low end (bit 0) by `count` positions.
A shift drops the bits that move past either end, and a rotation brings them back in at the other end.

### `shift_left`

Shifts the bits of an Int toward the high end by `count` positions, filling the low end with zeros.

```frost illustrative
bits.shift_left(int, count)
```

Shifting left by `count` multiplies by 2 to the power `count`, as long as the product is within the Int range:

```frost
bits.shift_left(3, 4)
#= {result: 48}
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

```frost illustrative
bits.shift_right_arithmetic(int, count)
```

The sign is kept, so a negative Int stays negative.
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

```frost illustrative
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

```frost illustrative
bits.rotate_left(int, count)
```

The least Int has only bit 63 set, so rotating it left by 1 brings that bit around to bit 0:

```frost
bits.rotate_left(-9223372036854775808, 1)
#= {result: 1}
```

Raises an error if `count` is outside 0 to 63.
[`rotate_right`] rotates the other way.

### `rotate_right`

Rotates the bits of an Int toward the low end by `count` positions: bits moved past bit 0 come back in at bit 63.

```frost illustrative
bits.rotate_right(int, count)
```

Rotating `1` right by 1 brings bit 0 around to bit 63, which gives the least Int:

```frost
bits.rotate_right(1, 1)
#= {result: -9223372036854775808}
```

Raises an error if `count` is outside 0 to 63.
[`rotate_left`] rotates the other way.

## Counting bits

### `popcount`

Counts the bits that are set in an Int.

```frost illustrative
bits.popcount(int)
```

A negative Int counts its sign bit too:

```frost
[bits.popcount(0b1011), bits.popcount(-1)]
#= {result: [3, 64]}
```

### `leading_zeros`

Counts the zero bits at the high end of an Int, from bit 63 down to the highest set bit.

```frost illustrative
bits.leading_zeros(int)
```

For a positive Int, `64 - bits.leading_zeros(int)` is the number of bits needed to write it in binary:

```frost
64 - bits.leading_zeros(255)
#= {result: 8}
```

It is 0 for a negative Int and 64 for `0`.

### `trailing_zeros`

Counts the zero bits at the low end of an Int, from bit 0 up to the lowest set bit.

```frost illustrative
bits.trailing_zeros(int)
```

It is the number of times the Int divides evenly by 2:

```frost
bits.trailing_zeros(0b101000)
#= {result: 3}
```

It is 64 for `0`.

## Byte order

### `swap_bytes`

Reverses the order of the eight octets (8-bit groups) of an Int.

```frost illustrative
bits.swap_bytes(int)
```

Bits 0 to 7 trade places with bits 56 to 63, bits 8 to 15 with bits 48 to 55, and so on.
This converts a number between big-endian and little-endian byte order:

```frost
bits.swap_bytes(0x0102_0304_0506_0708) == 0x0807_0605_0403_0201
#= {result: true}
```

## Wrapping arithmetic

Int arithmetic raises an error when its result is outside the Int range ([`lang.types.numbers`]).
These functions wrap around instead: the result is the lowest 64 bits of the exact result, read as an Int.
They never raise an error.
When the exact result is within the Int range, each gives the same result as its operator (`+`, `-`, `*`, or unary `-`).
This suits hashes, checksums, and other calculations made modulo 2 to the power 64.

### `wrapping_add`

Adds two Ints, wrapping around on overflow.

```frost illustrative
bits.wrapping_add(a, b)
```

```frost
bits.wrapping_add(9223372036854775807, 1)
#= {result: -9223372036854775808}
```

### `wrapping_sub`

Subtracts `b` from `a`, wrapping around on overflow.

```frost illustrative
bits.wrapping_sub(a, b)
```

```frost
bits.wrapping_sub(-9223372036854775808, 1)
#= {result: 9223372036854775807}
```

### `wrapping_mul`

Multiplies two Ints, wrapping around on overflow.

```frost illustrative
bits.wrapping_mul(a, b)
```

```frost
bits.wrapping_mul(9223372036854775807, 2)
#= {result: -2}
```

### `wrapping_neg`

Negates an Int, wrapping around on overflow.

```frost illustrative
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

```frost illustrative
bits.float_to_bits(float)
```

```frost
bits.float_to_bits(1.0) == 0x3ff0_0000_0000_0000
#= {result: true}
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

```frost illustrative
bits.float_from_bits(int)
```

It turns the result of [`float_to_bits`] back into the same Float, `-0.0` included.
For a positive Float, adding 1 to its bits gives the next greater Float:

```frost
bits.float_from_bits(bits.float_to_bits(1.0) + 1)
#= {result: 1.0000000000000002}
```

Frost's Floats are always finite ([`lang.types.numbers`]), so it returns `null` for the encoding of a NaN or an infinity:

```frost
bits.float_from_bits(0x7ff0_0000_0000_0000)
#= {result: null}
```
