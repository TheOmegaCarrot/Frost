# Math

The `std.math` module holds numeric functions: rounding, powers and roots, logarithms,
trigonometry, and a few more, along with constants such as pi.
Import it with:

```frost illustrative
def math = import('std.math')
```

Every function takes Ints and Floats, except [`special_float`], which takes a String.
Passing any other type raises an error.
A function computed in floating point, such as [`sqrt`] or [`sin`], returns a Float even when given an Int.

A Float is always finite ([`lang.types.numbers`]).
So a function whose result would be NaN or infinite raises an error instead:

```frost
math.sqrt(-1)
#= {raises: 'finite'}
```

For NaN or an infinity in data to write out, use `special_float`.

## Rounding

These functions turn a number into an Int.

### `round`

Rounds a number to the nearest Int.

```frost illustrative
math.round(number)
```

A Float exactly halfway between two Ints rounds away from zero.
An Int is returned unchanged.
Raises an error if the result is outside the Int range.

```frost
[math.round(2.4), math.round(2.5), math.round(-2.5)]
#= {result: [2, 3, -3]}
```

[`floor`], [`ceil`], and [`trunc`] each round in one direction.

### `floor`

Rounds a number down to an Int.

```frost illustrative
math.floor(number)
```

Returns the greatest Int that is less than or equal to `number`.
An Int is returned unchanged.
Raises an error if the result is outside the Int range.

```frost
[math.floor(2.9), math.floor(-2.1)]
#= {result: [2, -3]}
```

### `ceil`

Rounds a number up to an Int.

```frost illustrative
math.ceil(number)
```

Returns the least Int that is greater than or equal to `number`.
An Int is returned unchanged.
Raises an error if the result is outside the Int range.

```frost
[math.ceil(2.1), math.ceil(-2.9)]
#= {result: [3, -2]}
```

### `trunc`

Rounds a number toward zero, to an Int.

```frost illustrative
math.trunc(number)
```

It drops the fractional part.
An Int is returned unchanged.
Raises an error if the result is outside the Int range.
[`global@to_int`] also truncates a Float, but gives `null` where `trunc` raises an error.

```frost
[math.trunc(2.7), math.trunc(-2.7)]
#= {result: [2, -2]}
```

## Arithmetic

These functions take absolute values, pick the lesser or greater of two numbers,
keep a number within a range, and interpolate between two numbers.

### `abs`

Returns the absolute value of a number.

```frost illustrative
math.abs(number)
```

An Int gives an Int, and a Float gives a Float.
Raises an error if `number` is the least Int, `-9223372036854775808`: its absolute value is too large for an Int.

```frost
[math.abs(-5), math.abs(2.5)]
#= {result: [5, 2.5]}
```

### `min`

Returns the lesser of two numbers.

```frost illustrative
math.min(a, b)
```

The result is an Int if both numbers are Ints, and a Float otherwise, even when the lesser one is the Int.
If neither is less than the other, as with `0.0` and `-0.0`, it returns `a`.
For the least element of an Array, use [`global@minimum`].

```frost
[math.min(3, 7), math.min(3, 7.5)]
#= {result: [3, 3.0]}
```

### `max`

Returns the greater of two numbers.

```frost illustrative
math.max(a, b)
```

The result is an Int if both numbers are Ints, and a Float otherwise, even when the greater one is the Int.
If neither is greater than the other, as with `0.0` and `-0.0`, it returns `a`.
For the greatest element of an Array, use [`global@maximum`].

```frost
[math.max(3, 7), math.max(7, 2.5)]
#= {result: [7, 7.0]}
```

### `clamp`

Keeps a number within a range.

```frost illustrative
math.clamp(number, low, high)
```

Returns `low` if `number` is less than `low`, `high` if `number` is greater than `high`, and `number` otherwise.
The result is an Int if all three arguments are Ints, and a Float otherwise.
Raises an error if `low` is greater than `high`.

```frost
[math.clamp(15, 0, 10), math.clamp(-3, 0, 10), math.clamp(4, 0, 10)]
#= {result: [10, 0, 4]}
```

### `lerp`

Returns the number a given fraction of the way from one number to another.

```frost illustrative
math.lerp(start, end, fraction)
```

This is linear interpolation.
A `fraction` of 0 gives exactly `start`, 1 gives exactly `end`, and 0.5 gives the point halfway between.
A `fraction` below 0 or above 1 gives a point beyond `start` or `end`.
The result is always a Float.
Raises an error if the result is too large for a Float.
It can also raise an error when a value it computes along the way is too large for a Float,
even if the result would fit.

```frost
[math.lerp(10, 20, 0.25), math.lerp(10, 20, 1.5)]
#= {result: [12.5, 25.0]}
```

## Powers and roots

These functions raise numbers to powers and take roots.

### `pow`

Raises a number to a power.

```frost illustrative
math.pow(base, exponent)
```

Frost has no power operator; `pow` takes its place.
If `base` and `exponent` are both Ints and `exponent` is zero or more, the result is an exact Int.
Otherwise the result is a Float.
`math.pow(0, 0)` is 1.

```frost
[math.pow(2, 10), math.pow(2, -1), math.pow(4, 0.5)]
#= {result: [1024, 0.5, 2.0]}
```

An Int result outside the Int range raises an error:

```frost
math.pow(2, 64)
#= {raises: 'Int result'}
```

To get a large result as a Float, pass a Float:

```frost
math.pow(2.0, 64)
#= {result: 1.8446744073709552e19}
```

A Float result that would be infinite or NaN also raises an error.
That happens when the result is too large for a Float,
when zero is raised to a negative power,
or when a negative number is raised to a power that is not a whole number.

### `sqrt`

Returns the square root of a number, as a Float.

```frost illustrative
math.sqrt(number)
```

Raises an error if `number` is less than zero.

```frost
[math.sqrt(16), math.sqrt(2)]
#= {result: [4.0, 1.4142135623730951]}
```

### `cbrt`

Returns the cube root of a number, as a Float.

```frost illustrative
math.cbrt(number)
```

Unlike [`sqrt`], it accepts a negative number.

```frost
[math.cbrt(27), math.cbrt(-8)]
#= {result: [3.0, -2.0]}
```

### `hypot`

Returns the length of a vector, from its two or three coordinates.

```frost illustrative
math.hypot(x, y)
math.hypot(x, y, z)
```

The length is the square root of the sum of the squares of the coordinates, as a Float.
It is also the distance from the origin to the point.
Unlike `math.sqrt(x * x + y * y)`, it does not raise an error when a square would be too large for a Float.
Raises an error only if the length itself is too large for a Float.

```frost
math.hypot(3, 4)
#= {result: 5.0}
```

## Exponentials and logarithms

These functions compute powers of e and 2, and logarithms in base e, 2, and 10.
Each returns a Float.

### `exp`

Returns e raised to a power.

```frost illustrative
math.exp(exponent)
```

Raises an error if the result is too large for a Float, which happens when `exponent` is above about 709.
The value of e is `math.nums.e`.

### `exp2`

Returns 2 raised to a power.

```frost illustrative
math.exp2(exponent)
```

Raises an error if `exponent` is 1024 or more.
For an exact Int power of 2, use [`pow`].

```frost
math.exp2(10)
#= {result: 1024.0}
```

### `expm1`

Returns e raised to a power, minus 1.

```frost illustrative
math.expm1(exponent)
```

When `exponent` is close to zero, this is more accurate than `math.exp(exponent) - 1`,
which loses most of its digits there.
Raises an error if the result is too large for a Float, which happens when `exponent` is above about 709.

### `log`

Returns the natural logarithm of a number: its logarithm in base e.

```frost illustrative
math.log(number)
```

Raises an error if `number` is zero or less.
[`log2`] and [`log10`] take other bases.
For any other base, divide by the logarithm of the base:

```frost
math.log(8) / math.log(2)
#= {result: 3.0}
```

### `log2`

Returns the base-2 logarithm of a number.

```frost illustrative
math.log2(number)
```

Raises an error if `number` is zero or less.

```frost
math.log2(8)
#= {result: 3.0}
```

### `log10`

Returns the base-10 logarithm of a number.

```frost illustrative
math.log10(number)
```

Raises an error if `number` is zero or less.

```frost
math.log10(1000)
#= {result: 3.0}
```

### `log1p`

Returns the natural logarithm of 1 plus a number.

```frost illustrative
math.log1p(number)
```

When `number` is close to zero, this is more accurate than `math.log(1 + number)`.
Raises an error if `number` is -1 or less.

## Trigonometry

These functions measure angles in radians, and each returns a Float.
To convert an angle in degrees to radians, multiply it by `math.nums.pi / 180`.

### `sin`

Returns the sine of an angle.

```frost illustrative
math.sin(angle)
```

```frost
math.sin(math.nums.pi / 2)
#= {result: 1.0}
```

### `cos`

Returns the cosine of an angle.

```frost illustrative
math.cos(angle)
```

```frost
math.cos(math.nums.pi)
#= {result: -1.0}
```

### `tan`

Returns the tangent of an angle.

```frost illustrative
math.tan(angle)
```

### `asin`

Returns the arcsine of a number: the angle whose sine is `number`, from -pi/2 to pi/2.

```frost illustrative
math.asin(number)
```

Raises an error if `number` is less than -1 or greater than 1.

```frost
math.asin(1) == math.nums.pi / 2
#= {result: true}
```

### `acos`

Returns the arccosine of a number: the angle whose cosine is `number`, from 0 to pi.

```frost illustrative
math.acos(number)
```

Raises an error if `number` is less than -1 or greater than 1.

```frost
math.acos(-1) == math.nums.pi
#= {result: true}
```

### `atan`

Returns the arctangent of a number: the angle whose tangent is `number`, from -pi/2 to pi/2.

```frost illustrative
math.atan(number)
```

To find the angle of a point, use [`atan2`].

### `atan2`

Returns the angle from the positive x axis to the point `(x, y)`.

```frost illustrative
math.atan2(y, x)
```

Note the order of the arguments: `y` comes first.
The angle is from -pi to pi.
Unlike `math.atan(y / x)`, it uses the signs of both coordinates to find the angle in the right quadrant,
and it accepts an `x` of zero.
For the point `(0, 0)` it returns `0.0`.
A negative zero counts as negative here: `math.atan2(0, -0.0)` is pi, and `math.atan2(-0.0, -1)` is -pi.

```frost
[math.atan2(1, 0) == math.nums.pi / 2, math.atan2(0, -1) == math.nums.pi]
#= {result: [true, true]}
```

## Hyperbolic functions

These functions are the hyperbolic counterparts of the trigonometric functions.
Each returns a Float.

### `sinh`

Returns the hyperbolic sine of a number.

```frost illustrative
math.sinh(number)
```

Raises an error if the result is too large for a Float, which happens when `number` is above about 710 or below about -710.

### `cosh`

Returns the hyperbolic cosine of a number.

```frost illustrative
math.cosh(number)
```

Raises an error if the result is too large for a Float, which happens when `number` is above about 710 or below about -710.

### `tanh`

Returns the hyperbolic tangent of a number.

```frost illustrative
math.tanh(number)
```

### `asinh`

Returns the inverse hyperbolic sine of a number.

```frost illustrative
math.asinh(number)
```

### `acosh`

Returns the inverse hyperbolic cosine of a number.

```frost illustrative
math.acosh(number)
```

Raises an error if `number` is less than 1.

### `atanh`

Returns the inverse hyperbolic tangent of a number.

```frost illustrative
math.atanh(number)
```

Raises an error if `number` is -1 or less, or 1 or more.

## Constants

### `nums`

A Map of the numeric constants below, such as `math.nums.pi`.

### `nums.pi`

Pi, the ratio of a circle's circumference to its diameter: `3.141592653589793`.

### `nums.tau`

Tau, twice pi: `6.283185307179586`.

### `nums.e`

Euler's number, the base of the natural logarithm: `2.718281828459045`.

### `nums.golden_ratio`

The golden ratio, (1 + the square root of 5) / 2: `1.618033988749895`.

### `nums.maxint`

The greatest Int: `9223372036854775807`.

### `nums.minint`

The least Int: `-9223372036854775808`.

### `nums.maxfloat`

The greatest Float: `1.7976931348623157e308`.

### `nums.minfloat`

The most negative Float: `-1.7976931348623157e308`.

### `nums.tinyfloat`

The least positive Float that has full precision: `2.2250738585072014e-308`.

Smaller positive Floats exist, down to about `5e-324`, but they hold fewer significant digits.

### `nums.float_epsilon`

The gap between `1.0` and the next greater Float: `2.220446049250313e-16`.

## Special Floats

### `special_float`

Returns NaN or an infinity, given its name.

```frost illustrative
math.special_float(name)
```

Use it to put NaN or an infinity into data in a format that allows them, such as TOML or YAML.
A Float is always finite, so the result is not a Float but an Opaque, described under `SpecialFloat` below.
`name` is `'nan'`, `'inf'`, or `'infinity'`, in any mix of upper and lower case.
It may begin with `+` or `-`.
Any other String gives `null`.
It does not read numbers: `'1e999'` gives `null`, not an infinity.
Raises an error if `name` is not a String.

```frost
math.special_float('-Infinity') == math.special_float('-inf')
#= {result: true}
```

```frost
[math.special_float('infinite'), math.special_float('1e999')]
#= {result: [null, null]}
```

### `SpecialFloat` {.type}

An Opaque holding NaN, positive infinity, or negative infinity: a floating-point value that no Float can hold.

[`special_float`] makes one.
Decoding data in a format that allows NaN and infinities, such as TOML or YAML, can give one too.
A script can store one and pass it along, as it can any Opaque ([`lang.types`]).
It is not a number: arithmetic on it, ordering it, and passing it to a function that takes numbers raise an error.

Two are equal when they are indistinguishable: when they hold the same value, bit for bit ([`lang.operators`]).
NaN has more than one bit pattern, so a NaN read from data may not equal `math.special_float('nan')`.
A NaN's sign is part of its value too:

```frost
math.special_float('nan') == math.special_float('-nan')
#= {result: false}
```

Its text form, from [`global@to_string`], names the value it holds:

```frost
to_string(math.special_float('-inf'))
#= {result: '<SpecialFloat: -inf>'}
```
