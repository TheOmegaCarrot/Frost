# Numbers

Frost has two numeric types. An Int is a whole number with a fixed range. A Float is a
floating-point number that is always finite. Both belong to the `Numeric` type category
([`lang.types`]).

## Int

An Int is a 64-bit signed integer, from `-9223372036854775808` (the least Int) to
`9223372036854775807` (the greatest Int). The [`std.math`] module provides both ends of the
range in its `nums` Map:

```frost
def math = import('std.math')
[math.nums.maxint, math.nums.minint]
#= {result: [9223372036854775807, -9223372036854775808]}
```

## Float

A Float is a 64-bit IEEE 754 floating-point number (a double). A Float is always finite: an
operation whose result would be NaN or infinite raises an error instead (see "Float
arithmetic" below). The functions in [`std.math`] follow the same rule:

```frost
def math = import('std.math')
math.sqrt(-1.0)
#= {raises: 'finite'}
```

Data from outside a script, such as a document in a data format, can hold NaN or an infinity.
Reading such a value gives an Opaque ([`lang.types`]) that stands for that value, not a Float.
[`std.math.special_float`] makes one in a script.

A Float's String form is what [`global@to_string`] returns and what interpolation shows
([`lang.types.text`]). It uses the fewest digits that give back the same Float, and it reads
as a Float literal. A whole Float keeps its `.0`, and a very large or very small Float uses an
exponent:

```frost
[to_string(3.0), to_string(0.1 + 0.2), to_string(1e15), to_string(1e16), $'${1.5e-7}']
#= {result: ['3.0', '0.30000000000000004', '1000000000000000.0', '1e16', '1.5e-7']}
```

## Numeric literals

A numeric literal is a decimal Int (`42`), an Int in another base (`0xff`), or a Float (`1.5`,
`1e3`).

A literal has no sign: `-5` is the unary `-` operator applied to `5`. Postfix operators (an
index, a field access, a call, or `@`) bind tighter than unary `-` ([`lang.operators`]). So
`-5 @ to_string()` negates the String `'5'`, which raises an error. Write
`(-5) @ to_string()` instead.

### Decimal Int literals

A decimal Int literal is a sequence of the digits `0` to `9`. Leading zeros are allowed, and
the literal is still decimal, never octal:

```frost
[42, 007, 0010]
#= {result: [42, 7, 10]}
```

### Based Int literals

A based Int literal starts with a prefix that names its base, followed by digits in that base:

| Prefix | Base | Digits |
|---|---|---|
| `0x` or `0X` | hexadecimal | `0` to `9`, and `a` to `f` in either case |
| `0o` or `0O` | octal | `0` to `7` |
| `0b` or `0B` | binary | `0` and `1` |

```frost
[0xff, 0XAbC, 0o17, 0O644, 0b1010, 0B1]
#= {result: [255, 2748, 15, 420, 10, 1]}
```

A based literal gives a magnitude, not a bit pattern. Sixteen `f`s are past the greatest Int,
so this literal is out of range. It is not the two's-complement `-1`; to get `-1`, write `-1`:

```rejected-frost
0xffffffffffffffff
```

In a hexadecimal literal, `e` and `E` are digits, not an exponent. So `0x1E+5` is the Int
`0x1E` plus `5`:

```frost
[0x1E+5, 0x1e5]
#= {result: [35, 485]}
```

A based literal extends over every letter, digit, and underscore after its prefix, and each
letter and digit must be a digit of its base. So `0bar` is a malformed binary literal, not `0`
next to the name `bar`, and `0o8` is an error. A prefix needs at least one digit: `0x` alone is
an error.

Only decimal literals can have a fraction or an exponent: `0x1p3` and `0x1.8` are errors.

### Float literals

A Float literal has a point, an exponent, or both:

- a whole part, a point, and a fraction: `3.5`, `0.0`;
- a point and a fraction, with no whole part: `.5`;
- an exponent: `e` or `E`, an optional `+` or `-`, and digits. Examples: `1e10`, `1E3`,
  `1e+2`, `3.14e-2`, `.25e-1`.

```frost
[3.5, .5, 1e10, 1E3, 1e+2, 3.14e-2, .25e-1]
#= {result: [3.5, 0.5, 10000000000.0, 1000.0, 100.0, 0.0314, 0.025]}
```

An exponent alone makes a Float, even for a whole number. `1e2` is the Float `100.0`, so it
does not equal the Int `100` ([`lang.operators`]):

```frost
[type(1e2), 1e2 == 100]
#= {result: ['Float', false]}
```

A point must have at least one digit after it. Write `1.0`, not `1.`, and `1.0e3`, not
`1.e3`:

```rejected-frost
1.
```

### Digit separators

An underscore, `_`, can group the digits of a numeric literal. It never changes the value. A
separator may follow any digit, a base prefix, or an exponent's `e` or sign, and several may
appear in a row:

```frost
[1_000_000, 1__2, 1_, 0xDEAD_BEEF, 0x_ff, 0b1111_0000]
#= {result: [1000000, 12, 1, 3735928559, 255, 240]}
```

```frost
[1_000.000_1, 1_.5, .5_, 1e1_0, 1e_5, 1e+_5, 1.5_e2]
#= {result: [1000.0001, 1.5, 0.5, 10000000000.0, 100000.0, 100000.0, 150.0]}
```

A separator is not a digit, so a prefix or an exponent still needs a real one: `0b__` and
`1e_` are errors. A separator never starts a number: `_1` is a name. It may not come right
after a point, or between an exponent's `e` and its sign: `1._5` is a field access (see "A
point after a number" below), and `1e_+5` is an error.

### Literal range

An Int literal must be within the Int range. A literal past it is a compile error, even in
code that never runs, such as an `if` branch that is never taken.

A Float literal stands for the Float nearest to the number written. The Int range does not
apply to it, so a number too large for an Int can be written as a Float, with a point or an
exponent:

```frost
[123456789012345678901234567890.0, 9223372036854775808e0]
#= {result: [1.2345678901234568e29, 9223372036854775808.0]}
```

The greatest finite Float is `1.7976931348623157e308`. A Float literal too large to be finite
is a compile error, even in code that never runs: `1e400` is an error, and so is `1.8e308`,
which rounds to infinity. A Float literal too small to represent, such as `1e-400`, rounds to
`0.0` without an error.

Literals in patterns ([`lang.patterns`]) follow the same rules.

### Writing the least Int

The least Int, `-9223372036854775808`, is written as a negated literal, even though its digits
alone are past the greatest Int. Any negated literal whose value is `9223372036854775808` is
the least Int, in any base. It works wherever an operand can go, including after a binary
operator and as a pattern ([`lang.patterns`]):

```frost
[
    -0x8000000000000000,
    1 + -9223372036854775808,
    match -9223372036854775808 { -9223372036854775808 => 'least', _ => 'other' },
]
#= {result: [-9223372036854775808, -9223372036854775807, 'least']}
```

This works only when the digits are the whole operand of a unary `-`. A postfix operator after
the literal applies to the digits first (see "Numeric literals" above), and the digits alone
are out of range, so it is a compile error. That includes a `.` or `@` at the start of the
next line, which continues the expression ([`lang.lexical`]):

```rejected-frost
-9223372036854775808 @ to_string()

def s = -9223372036854775808
    @ to_string()
```

Parentheses around the digits, `-(9223372036854775808)`, and a binary minus,
`0 - 9223372036854775808`, are compile errors too.

To use the least Int in a longer expression, put the negated literal in parentheses, or bind
it to a name first:

```frost
def least = -9223372036854775808

[(-9223372036854775808) @ to_string(), least @ to_string()]
#= {result: ['-9223372036854775808', '-9223372036854775808']}
```

### A point after a number

After a number, a point followed by a digit continues the number, as in `1.5`. A point
followed by anything else starts a field access ([`lang.expressions`]), which raises an error
when it runs, because a number is not a Map. So `1.x`, `1._5`, and the `.e3` in `1.5.e3` are
field accesses:

```frost
1._5
#= {raises: 'index'}
```

The exception is a point followed by an exponent, as in `1.e3`: that is a malformed Float (see
"Float literals" above).

A point followed by a digit always starts a Float, even after a name. So `xs.1` is the name
`xs` followed by the Float `.1`, which is an error:

```rejected-frost
def xs = [10, 20]
xs.1
```

To get an element, index with brackets, as in `xs[1]`.

## Int overflow

Int arithmetic is exact and never wraps. When the exact result is outside the Int range, the
operation raises an error:

```frost
9223372036854775807 + 1
#= {raises: 'overflow'}
```

Negation overflows only for the least Int, and division only for the least Int divided by
`-1`:

```frost
-9223372036854775808 / -1
#= {raises: 'overflow'}
```

The remainder `%` never overflows: `n % -1` is `0` for every Int `n`, including the least Int:

```frost
-9223372036854775808 % -1
#= {result: 0}
```

Unlike an out-of-range literal (see "Literal range" above), arithmetic on literals alone that
overflows still compiles. It raises an error only if it runs:

```frost
if false: 9223372036854775807 + 1
else: 'never ran'
#= {result: 'never ran'}
```

A [`std.math`] function raises an error when its Int result would be outside the range:

```frost
def math = import('std.math')
math.abs(-9223372036854775808)
#= {raises: 'Int result'}
```

For wrapping arithmetic, [`std.bits`] provides [`std.bits.wrapping_add`],
[`std.bits.wrapping_sub`], [`std.bits.wrapping_mul`], and [`std.bits.wrapping_neg`]. They wrap
around the range instead of raising an error:

```frost
def bits = import('std.bits')
[bits.wrapping_add(9223372036854775807, 1), bits.wrapping_neg(-9223372036854775808)]
#= {result: [-9223372036854775808, -9223372036854775808]}
```

## Float arithmetic

Float arithmetic follows IEEE 754: each operation rounds its exact result to the nearest
Float. When the rounded result is too large to be finite, the operation raises an error:

```frost
1.7976931348623157e308 * 2.0
#= {raises: 'Infinity'}
```

An exact result above the greatest Float is not an error if it rounds down to the greatest
Float:

```frost
1.7976931348623157e308 + 1.0
#= {result: 1.7976931348623157e308}
```

A result too small to represent rounds to `0.0` without an error. A result between zero and
the smallest normal Float is kept as a subnormal value, not flushed to zero:

```frost
def smallest = 5e-324
def smallest_normal = 2.2250738585072014e-308

[smallest / 2.0, smallest_normal / 4.0, smallest_normal / 4.0 * 4.0]
#= {result: [0.0, 5.562684646268003e-309, 2.2250738585072014e-308]}
```

Here `smallest` is the smallest positive Float, so half of it rounds to zero.

## Signed zero

A Float zero has a sign: `-0.0` and `0.0` are distinct values. `==` treats them as unequal.
Ordering treats them as equal, so neither is less than the other. An Int zero has no sign:
`-0` is `0`:

```frost
[-0.0 == 0.0, -0.0 < 0.0, -0.0 <= 0.0, 0.0 <= -0.0, -0 == 0]
#= {result: [false, false, true, true, true]}
```

Arithmetic gives zeros their sign as IEEE 754 does. Negating `0.0` gives `-0.0`, and so does a
zero product or quotient with one negative operand, even when the zero is the Int `0`. A sum
of the two zeros is `0.0`:

```frost
[-(0.0), 0.0 * -1.0, 0.0 / -1.0, 0 * -1.0, -0.0 + 0.0]
#= {result: [-0.0, -0.0, -0.0, -0.0, 0.0]}
```

The String form of `-0.0` shows its sign: `to_string(-0.0)` is `'-0.0'`. The two zeros are
distinct Map keys ([`lang.types.collections`]), and a `-0.0` pattern does not match `0.0`
([`lang.patterns`]).

## Int and Float together

In arithmetic that mixes an Int and a Float ([`lang.operators`]), the Int first becomes the
nearest Float. Then the Float operation runs and rounds its result.

An Int above `9007199254740992`, or below `-9007199254740992`, may have no exact Float.
Converting it rounds it, and then the operation rounds again. So adding `0.0` to an Int can
change its value, and the result can compare as less than or greater than the Int:

```frost
def past_exact = 9007199254740993

[past_exact + 0.0, past_exact + 0.0 < past_exact, past_exact + 0.5]
#= {result: [9007199254740992.0, true, 9007199254740992.0]}
```

Mixed arithmetic is Float arithmetic, so it never overflows the Int range. The greatest Int
plus `1.0` is a Float past it:

```frost
def greatest = 9223372036854775807

greatest + 1.0
#= {result: 9223372036854775808.0}
```

Each operation's result type depends only on its own two operands. A Float elsewhere in the
expression does not matter. Operators of equal precedence group left to right, so in
`greatest + 1 + 0.5`, the Int sum `greatest + 1` overflows before the Float is added:

```frost
def greatest = 9223372036854775807

greatest + 1 + 0.5
#= {raises: 'overflow'}
```

Parenthesizing so the Float is added first, as in `greatest + (1 + 0.5)`, avoids the overflow.
In the same way, `7 / 2 * 1.0` divides two Ints, rounding toward zero, before the Float is
used. In `7 * 1.0 / 2`, the Float comes first, so the fraction is kept:

```frost
def greatest = 9223372036854775807

[greatest + (1 + 0.5), 7 / 2 * 1.0, 7 * 1.0 / 2]
#= {result: [9223372036854775808.0, 3.0, 3.5]}
```

## Habits from other languages

- A type suffix, as in `10n`, `1L`, or `1.5f`, is rejected: it reads as a number followed by a
  name. Write the plain number: `10`, `1.5`.
- `NaN`, `inf`, and `Infinity` are ordinary names, not defined unless bound. Those values are
  Opaques (see "Float" above).
- A digit separator is `_`, as in `1_000`, never a comma. Where a comma separates elements, as
  in an Array or a call's arguments, `1,000` is two values, `1` and `000` (which is `0`):

```frost
[1,000]
#= {result: [1, 0]}
```
