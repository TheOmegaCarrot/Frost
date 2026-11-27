# Numbers

Frost has two numeric types. An Int is a whole number with a fixed range. A Float is a
floating-point number that is always finite. Both belong to the `Numeric` type category
([`lang.types`]). This page covers what each type holds, how to write numbers, and the rules
for overflow, signed zero, rounding, and mixing the two types.

## Int

An Int is a 64-bit signed integer. It ranges from `-9223372036854775808`, the least (most
negative) Int, to `9223372036854775807`, the greatest Int:

```frost
[9223372036854775807, -9223372036854775808, type(42)]
#= {result: [9223372036854775807, -9223372036854775808, 'Int']}
```

The [`std.math`] module provides both ends of the range in its `nums` Map:

```frost
def math = import('std.math')
[math.nums.maxint, math.nums.minint]
#= {result: [9223372036854775807, -9223372036854775808]}
```

Int arithmetic never leaves this range. A result past either end raises an error (see "Int
overflow" below).

An Int zero has no sign. `-0` is the same value as `0`, and its String form is `'0'`:

```frost
[-0, -0 == 0, type(-0), to_string(-0)]
#= {result: [0, true, 'Int', '0']}
```

## Float

A Float is a 64-bit IEEE 754 floating-point number (a double):

```frost
[3.5, type(3.5), type(2.0)]
#= {result: [3.5, 'Float', 'Float']}
```

A Float is always finite: no Float is NaN or infinite. An operation whose result would be NaN
or infinite raises an error instead (see "Float arithmetic" below). The functions in
[`std.math`] follow the same rule:

```frost
def math = import('std.math')
math.sqrt(-1.0)
#= {raises: 'finite'}
```

Data from outside a script, such as a document in a data format, can hold NaN or an infinity.
Reading such data gives a value that stands for the NaN or infinity. That value is an Opaque
([`lang.types`]), not a Float. To make one in a script, such as for data to write out, use
[`std.math.special_float`].

A Float zero has a sign: `-0.0` and `0.0` are two distinct values (see "Signed zero" below).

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

A literal has no sign. `-5` is the unary `-` operator applied to the literal `5`
([`lang.operators`]). Usually this makes no difference. It does when a postfix operator
follows the literal: an index, a field access, `@`, or a call. Those bind tighter than unary
`-` (see precedence on [`lang.operators`]), so they apply to the literal first, and the `-`
applies to their result. So `-5 @ to_string()` is `-(5 @ to_string())`, which negates the
String `'5'` and raises an error. To thread a negative number, put it in parentheses:
`(-5) @ to_string()`.

### Decimal Int literals

A decimal Int literal is a sequence of the digits `0` to `9`. Leading zeros are allowed, and
the literal is still decimal, never octal:

```frost
[42, 007, 0010, 0]
#= {result: [42, 7, 10, 0]}
```

Leading zeros do not affect whether a literal is in range. Only the value matters, not the
number of digits:

```frost
0000000000000000000009223372036854775807
#= {result: 9223372036854775807}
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

A negative based Int is written with unary `-`, like any negative number:

```frost
[-0xff, -0b101, -0x8000000000000000]
#= {result: [-255, -5, -9223372036854775808]}
```

A based literal gives a magnitude, not a bit pattern. Sixteen `f`s are past the greatest Int,
so this literal is out of range. It is not the two's-complement `-1`; to get `-1`, write `-1`:

```rejected-frost
0xffffffffffffffff
```

In a hexadecimal literal, `e` and `E` are digits, not an exponent. A `+` or `-` after them is
an operator. So `0x1E+5` is the Int `0x1E` plus `5`, not a Float:

```frost
[0x1E+5, 0x1e5, type(0x1E+5)]
#= {result: [35, 485, 'Int']}
```

A based literal extends over every letter, digit, and underscore after its prefix. Each letter
and digit must be a digit of its base, or the whole literal is an error. So `0bar` is a
malformed binary literal, not `0` followed by the name `bar`. `0b102` and `0o8` are errors for
the same reason. A prefix must be followed by at least one digit: `0x` alone is an error.

Only decimal literals can have a fraction or an exponent. There are no hexadecimal Floats.
`0x1p3` is a malformed hexadecimal literal. `0x1.8` is the Int `0x1` followed by the Float
`.8`, two operands with nothing between them, which is an error. Write a decimal Float, such as
`1.5`, instead.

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

A Float with no whole part can follow an operator directly: `1+.5` is `1.5`.

An exponent alone makes a Float, even for a whole number. `1e2` is the Float `100.0`, so it
does not equal the Int `100`:

```frost
[type(1e2), 1e2 == 100, 1e2 == 100.0]
#= {result: ['Float', false, true]}
```

Leading zeros change nothing, in the whole part or in the exponent:

```frost
[007.25, 1e00, 15e-01]
#= {result: [7.25, 1.0, 1.5]}
```

A point must have at least one digit after it. Write `1.0`, not `1.`, and `1.0e3`, not
`1.e3`:

```rejected-frost
1.
```

An exponent must have digits too: `1e` and `1.5e+` are errors.

A literal cannot contain a space. `1 .5` is the Int `1` followed by the Float `.5`, two
operands with nothing between them, which is an error.

### Digit separators

An underscore, `_`, can group the digits of a numeric literal. It never changes the value.
After a literal's first character, a separator can go anywhere except the few positions listed
below. That includes between two digits, several in a row, at the end, and right after a base
prefix such as `0x`. Separators work in decimal and based Ints, and in a Float's whole part,
fraction, and exponent:

```frost
[1_000_000, 1__2, 1_, 0xDEAD_BEEF, 0x_ff, 0b1111_0000]
#= {result: [1000000, 12, 1, 3735928559, 255, 240]}
```

```frost
[1_000.000_1, 1_.5, .5_, 1e1_0, 1e_5, 1e+_5, 1.5_e2]
#= {result: [1000.0001, 1.5, 0.5, 10000000000.0, 100000.0, 100000.0, 150.0]}
```

A separator is never a digit, and it never starts a number. This rules out a few positions:

- A leading `_` makes a name: `_1` is a name, not the Int `1`.
- A prefix or an exponent needs at least one real digit: `0b__` and `1e_` are errors.
- An exponent's sign comes right after the `e`. A separator may follow the sign, as in
  `1e+_5`, but may not come before it: `1e_+5` is an error.
- A point must be followed by a digit, not a separator. `1._5` is a field access (see "A point
  after a number" below), and `._5` is an error.
- A separator may follow a base prefix, as in `0x_ff`, but may not split it. `0_x10` is the
  Int `0_` followed by the name `x10`, which is an error.

### Literal range

An Int literal must be within the Int range. A literal past it is a compile error, even in
code that never runs, such as an `if` branch that is never taken. Arithmetic whose result is
past the range is a different matter (see "Int overflow" below).

A Float literal stands for the Float nearest to the decimal number written. Digits beyond a
Float's precision are rounded away, so `0.1` is not exactly one tenth. The Int range does not
apply to Float literals: a number too large for an Int is fine as a Float literal, written with
a point or an exponent:

```frost
[
    0.1000000000000000055511151231257827 == 0.1,
    123456789012345678901234567890.0 == 1.2345678901234568e29,
    9223372036854775808e0,
]
#= {result: [true, true, 9223372036854775808.0]}
```

The greatest finite Float, `1.7976931348623157e308`, and the smallest positive Float,
`5e-324`, can both be written:

```frost
[1.7976931348623157e308, 5e-324]
#= {result: [1.7976931348623157e308, 5e-324]}
```

A Float literal too large to be finite is a compile error, even in code that never runs. So
`1e400` and `-1e400` are errors, and so is `1.8e308`, which rounds to infinity.

A Float literal too small to represent rounds to `0.0` without an error. A zero with a huge
exponent, such as `0e400`, is also `0.0`:

```frost
[1e-400, 0e400]
#= {result: [0.0, 0.0]}
```

Literals in patterns ([`lang.patterns`]) follow the same rules. A malformed literal, an
out-of-range Int, or an infinite Float in a pattern is a compile error too.

### Writing the least Int

The least Int, `-9223372036854775808`, is written as a negated literal, even though its digits
alone are past the greatest Int. Any negated literal whose value is `9223372036854775808` is
the least Int, in any base, with or without a space after the `-`:

```frost
[-9223372036854775808, - 9223372036854775808, -0x8000000000000000, type(-9223372036854775808)]
#= {result: [-9223372036854775808, -9223372036854775808, -9223372036854775808, 'Int']}
```

It works wherever an operand can go, including inside parentheses and after a binary operator:

```frost
[(-9223372036854775808), 1 + -9223372036854775808]
#= {result: [-9223372036854775808, -9223372036854775807]}
```

It is also a pattern ([`lang.patterns`]):

```frost
def math = import('std.math')
match math.nums.minint { -9223372036854775808 => 'least', _ => 'other' }
#= {result: 'least'}
```

This works only when the digits are the whole operand of a unary `-`. A postfix operator after
the literal applies to the digits first (see "Numeric literals" above), and the digits alone
are out of range. So a postfix operator right after it is a compile error. That includes a
`.` or `@` at the start of the next line, which continues the expression ([`lang.lexical`]):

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

After a number, a point followed by a digit continues the number, as in `1.5`. Otherwise, the
point starts a field access ([`lang.expressions`]), with one exception given below. The field
access compiles, but raises an error when it runs, because a number is not a Map. This happens
in three cases:

- A point followed by a name: `1.x`. This includes `1.e`, since an `e` with no digits after
  it is not an exponent.
- A point followed by a separator: `1._5` is the field `_5` on the Int `1`.
- A second point: in `1.5.e3`, the Float `1.5` is complete, and `.e3` is a field access on it.

```frost
1._5
#= {raises: 'index'}
```

The exception is a point followed by an exponent, as in `1.e3` or `1.e+5`. That is a
malformed Float, not a field access (see "Float literals" above).

A point followed by a digit always starts a Float, even after a name. So `xs.1` does not get
an element: it is the name `xs` followed by the Float `.1`, which is an error:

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

For example, a factorial fits in an Int up to `20`, and overflows at `21`:

```frost
defn factorial(n) -> if n <= 1: 1 else: n * factorial(n - 1)

factorial(20)
#= {result: 2432902008176640000}
```

```frost
defn factorial(n) -> if n <= 1: 1 else: n * factorial(n - 1)

factorial(21)
#= {raises: 'overflow'}
```

Addition, subtraction, and multiplication overflow whenever the exact result is outside the
range. A result inside the range is fine, even right at an end. The remainder `%` never
overflows: `n % -1` is `0` for every Int `n`, including the least Int:

```frost
def least = -9223372036854775808

[least % -1, least + 1, 9223372036854775806 + 1]
#= {result: [0, -9223372036854775807, 9223372036854775807]}
```

Negation overflows only for the least Int:

```frost
def least = -9223372036854775808

-least
#= {raises: 'overflow'}
```

Division overflows only for the least Int divided by `-1`:

```frost
-9223372036854775808 / -1
#= {raises: 'overflow'}
```

The operators themselves, including how `/` and `%` round, are on [`lang.operators`].

An overflow raises an error at the step where it happens. A later step that would bring the
value back into range never runs:

```frost
def greatest = 9223372036854775807

greatest + 1 - 1
#= {raises: 'overflow'}
```

Overflow raises an error wherever the operation runs. That includes a function passed to a
global such as [`global@reduce`]:

```frost
[9223372036854775807, 1] @ reduce($($1 + $2))
#= {raises: 'overflow'}
```

Catching an error is on [`lang.errors`].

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
Float. `==` compares the rounded values exactly, so the rounding can show:

```frost
[0.1 + 0.2, 0.1 + 0.2 == 0.3, 0.5 + 0.25 == 0.75]
#= {result: [0.30000000000000004, false, true]}
```

When a result rounds to a value too large to be finite, the operation raises an error:

```frost
1.7976931348623157e308 * 2.0
#= {raises: 'Infinity'}
```

An exact result slightly above the greatest Float is not an error if it rounds down to the
greatest Float. For example, adding a small Float to the greatest Float gives the greatest
Float:

```frost
1.7976931348623157e308 + 1.0
#= {result: 1.7976931348623157e308}
```

As with Ints, the error happens at the step that overflows, even if a later step would bring
the value back into range:

```frost
1e308 + 1e308 - 1e308
#= {raises: 'Infinity'}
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

The remainder operator `%` does not accept Floats. Division by zero and `%` are covered on
[`lang.operators`].

## Signed zero

A Float zero has a sign: `-0.0` and `0.0` are distinct values. `==` treats them as unequal.
Ordering treats them as equal, so neither is less than the other:

```frost
[-0.0 == 0.0, -0.0 != 0.0, -0.0 < 0.0, -0.0 <= 0.0, 0.0 <= -0.0]
#= {result: [false, true, false, true, true]}
```

Arithmetic gives zeros their sign as IEEE 754 does. Negating `0.0` gives `-0.0`. A zero
product or quotient with one negative operand is `-0.0`. This holds even when the zero is the
Int `0`, which first becomes the Float `0.0` (see "Int and Float together" below):

```frost
[-0.0 == -(0.0), 0.0 * -1.0, 0.0 / -1.0, 0 * -1.0]
#= {result: [true, -0.0, -0.0, -0.0]}
```

A sum of two zeros is `-0.0` only when both are `-0.0`. A difference of two zeros is `-0.0`
only for `-0.0 - 0.0`. Every other sum or difference of two zeros is `0.0`:

```frost
[-0.0 + -0.0, -0.0 - 0.0, -0.0 + 0.0, 0.0 - -0.0, -0.0 - -0.0, 0.0 - 0.0]
#= {result: [-0.0, -0.0, 0.0, 0.0, 0.0, 0.0]}
```

A negative zero keeps its sign everywhere, including inside an Array or a Map. Its String form
shows the sign:

```frost
def zeros = [0.0, -0.0]
def m = {zero: -0.0}

[to_string(zeros[0]), to_string(zeros[1]), to_string(m.zero), to_string(-0.0)]
#= {result: ['0.0', '-0.0', '-0.0', '-0.0']}
```

The two zeros are distinct Map keys ([`lang.types.collections`]). A `-0.0` pattern does not
match `0.0` ([`lang.patterns`]). Both zeros are truthy, as every number is
([`lang.expressions`]).

## Int and Float together

### Equality and ordering

An Int never equals a Float, even of the same value. Ordering compares an Int and a Float by
their exact values ([`lang.operators`]). Int and Float Map keys are distinct
([`lang.types.collections`]).

### Mixed arithmetic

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

[`global@to_int`] and [`global@to_float`] convert between the two types ([`lang.types`]).

## Habits from other languages

Some number forms from other languages do not exist in Frost:

- There are no type suffixes. `10n`, `1L`, `10i64`, and `1.5f` are each a number followed by
  a name, which is an error. Write the plain number: `10`, `1.5`.
- A comma does not group digits. Use a digit separator instead: `1_000`.
- There are no NaN or infinity literals. `NaN`, `inf`, and `Infinity` are ordinary names, not
  defined unless bound.

Where a comma cannot appear, `1,000` is an error. Where a comma separates elements, as in an
Array or a call's arguments, `1,000` is not an error: it is two separate values, `1` and `000`
(which is `0`):

```frost
[1,000]
#= {result: [1, 0]}
```

Other habits are covered above: octal-looking leading zeros under "Decimal Int literals", a
trailing point under "Float literals", hexadecimal Floats under "Based Int literals", and
wrapping arithmetic under "Int overflow".
