# Numbers

Frost has two numeric types: Int, a whole number of fixed range, and Float, a finite
floating-point number. Both are in the `Numeric` type category ([`lang.types`]). This page
covers what each type holds, how numbers are written, the rules for overflow, signed zero, and
rounding, and how the two types meet.

## Int

An Int is a 64-bit signed integer. Its range runs from `-9223372036854775808`, the least Int,
to `9223372036854775807`, the greatest Int:

```frost
[9223372036854775807, -9223372036854775808, type(42)]
#= {result: [9223372036854775807, -9223372036854775808, 'Int']}
```

The [`std.math`] module holds the two range ends as `nums.maxint` and `nums.minint`. Int
arithmetic never leaves the range: a result past either end raises an error (see "Int
overflow" below).

An Int zero has no sign. `-0` is `0`, and nothing tells them apart, not even their String form:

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
or infinite raises an error instead (see "Float arithmetic" below). A Float does have a signed
zero: `-0.0` and `0.0` are two distinct values (see "Signed zero" below).

The [`std.math`] module's functions follow the same rule. One whose result would be NaN or
infinite raises an error:

```frost
def math = import('std.math')
math.sqrt(-1.0)
#= {raises: 'no finite result'}
```

To exchange data that holds NaN or an infinity, [`std.math.special_float`] makes a value
standing for one; that value is an Opaque, not a Float.

A Float's String form, as [`global@to_string`] gives it and interpolation shows it
([`lang.types.text`]), uses the fewest digits that denote the same Float. It reads as a Float
literal: a whole Float keeps its `.0`, and a large or small magnitude takes an exponent:

```frost
[to_string(3.0), to_string(0.1 + 0.2), to_string(1e15), to_string(1e16), $'${1.5e-7}']
#= {result: ['3.0', '0.30000000000000004', '1000000000000000.0', '1e16', '1.5e-7']}
```

## Numeric literals

A numeric literal is a decimal Int (`42`), an Int in another base (`0xff`), or a Float (`1.5`,
`1e3`). A literal has no sign: `-5` is the unary `-` applied to the literal `5`
([`lang.operators`]). Anything that binds tighter than unary `-`, such as a call or `@`
(see precedence on [`lang.operators`]), takes the literal before the `-` does.

The least Int is written the same way, with restrictions of its own (see "Writing the least
Int" below).

### Decimal Int literals

A decimal Int literal is a sequence of the digits `0` to `9`. Leading zeros are decimal, never
octal:

```frost
[42, 007, 0010, 0]
#= {result: [42, 7, 10, 0]}
```

Leading zeros never push a literal out of range. Only its value counts, not how many digits
are written:

```frost
0000000000000000000009223372036854775807
#= {result: 9223372036854775807}
```

### Based Int literals

A based Int literal is a prefix naming the base, then digits of that base:

| Prefix | Base | Digits |
|---|---|---|
| `0x` or `0X` | hexadecimal | `0` to `9`, and `a` to `f` in either case |
| `0o` or `0O` | octal | `0` to `7` |
| `0b` or `0B` | binary | `0` and `1` |

```frost
[0xff, 0XAbC, 0o17, 0O644, 0b1010, 0B1]
#= {result: [255, 2748, 15, 420, 10, 1]}
```

In a hexadecimal literal, `e` and `E` are digits, never an exponent. A sign after one is an
operator, so `0x1E+5` is the Int `0x1E` plus `5`, not a Float:

```frost
[0x1E+5, 0x1e5, type(0x1E+5)]
#= {result: [35, 485, 'Int']}
```

A based literal writes a magnitude, not a bit pattern. Sixteen `f`s are past the greatest Int,
not the two's-complement `-1`, and are rejected as out of range:

```rejected-frost
0xffffffffffffffff
```

A negative based Int is a negated literal:

```frost
[-0xff, -0b101, -0x8000000000000000]
#= {result: [-255, -5, -9223372036854775808]}
```

A based literal runs to the end of its word. Any letter or digit in it that is not a digit of
its base makes the whole literal an error, such as "invalid character `a` in binary Int
literal". So `0bar` is a malformed binary literal, not `0` followed by the name `bar`; `0b102`
and `0o8` are malformed too:

```rejected-frost
0bar
```

A prefix with no digits after it is an error, such as "hexadecimal Int literal with no digits"
for `0x`.

Only decimal literals have a fraction or an exponent. There is no hexadecimal Float. `0x1p3`
is a malformed hexadecimal literal. `0x1.8` is the Int `0x1` followed by the Float `.8`, two
operands with nothing between them:

```rejected-frost
0x1.8
```

### Float literals

A Float literal has a point, an exponent, or both:

- a whole part, a point, and a fraction: `3.5`, `0.0`;
- a leading point and a fraction, with no whole part: `.5`;
- an exponent, `e` or `E`, then an optional sign, `+` or `-`, then digits: `1e10`, `1E3`,
  `1e+2`, `3.14e-2`, `.25e-1`.

```frost
[3.5, .5, 1e10, 1E3, 1e+2, 3.14e-2, .25e-1, 1+.5]
#= {result: [3.5, 0.5, 10000000000.0, 1000.0, 100.0, 0.0314, 0.025, 1.5]}
```

An exponent alone makes a Float, even of a whole value. `1e2` is the Float `100.0`, and so it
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

A point needs digits after it. `1.` and `1.e3` are errors, with help that adds a digit to the
literal written (for `1.`, "a Float needs digits after its point, like `1.0`"):

```rejected-frost
1.e3
```

An exponent needs digits too: `1e` and `1.5e+` are errors, with help that completes the
literal written (for `1e`, "an exponent needs digits, like `1e3`").

No space may appear inside a literal: `1 .5` is two operands.

### Digit separators

A digit separator is an underscore, `_`, that groups digits. It may appear anywhere after a
literal's first digit, and never changes the value. Separators may repeat, trail, and appear
in every literal form: a decimal or based Int, and a Float's whole part, fraction, and
exponent:

```frost
[1_000_000, 1__2, 1_, 0xDEAD_BEEF, 0x_ff, 0b1111_0000]
#= {result: [1000000, 12, 1, 3735928559, 255, 240]}
```

```frost
[1_000.000_1, 1_.5, .5_, 1e1_0, 1e_5, 1e+_5, 1.5_e2]
#= {result: [1000.0001, 1.5, 0.5, 10000000000.0, 100000.0, 100000.0, 150.0]}
```

A separator never begins a number, and is never a digit:

- A leading `_` makes a name: `_1` is a name, not the Int `1`.
- A prefix followed only by separators has no digits, nor does an exponent of separators
  alone: `0b__` and `1e_` are errors. So is `1e_+5`: an exponent's sign comes directly after
  its `e`, and a separator may follow the sign but never precede it.
- A point is followed by a digit, never a separator: `1._5` is a field access (see "A point
  after a number" below), and `._5` is an error.
- A separator may follow a base prefix but never split it. `0_x10` is the Int `0_` followed by
  the name `x10`:

```rejected-frost
0_x10
```

### Literal range

An Int literal past the range is the compile error "Int literal out of range", whose label
reads "an Int is from -9223372036854775808 to 9223372036854775807". It is rejected even in code
that never runs, such as a branch that is never taken:

```rejected-frost
if false: 9223372036854775808
else: 0
```

Arithmetic past the range is different: it compiles, and raises an error only if it runs (see
"Int overflow" below).

A Float literal denotes the Float nearest the decimal written. Digits past a Float's precision
are rounded away, and `0.1` is not exactly a tenth. A Float literal is not held to the Int
range, so digits that would put an Int literal out of range are fine with a point or an
exponent:

```frost
[
    0.1000000000000000055511151231257827 == 0.1,
    123456789012345678901234567890.0 == 1.2345678901234568e29,
    9223372036854775808e0,
]
#= {result: [true, true, 9223372036854775808.0]}
```

A Float literal too large to be finite is the compile error "Frost Float cannot be NaN or
Infinity", even in code that never runs. The greatest finite Float, `1.7976931348623157e308`,
is writable; `1.8e308` rounds to infinity, and is rejected:

```rejected-frost
1e400
-1e400
1.8e308
```

A literal too small to represent rounds to zero, an ordinary Float, as does zero with any
exponent:

```frost
[1.7976931348623157e308 > 1e308, 5e-324 > 0.0, 1e-400, 0e400]
#= {result: [true, true, 0.0, 0.0]}
```

A literal in a pattern ([`lang.patterns`]) follows the same rules: a malformed literal, an
out-of-range Int, or an infinite Float there is a compile error too.

### Writing the least Int

The least Int, `-9223372036854775808`, is written as a negated literal, though its magnitude
alone is past the greatest Int. Any negated literal of that magnitude is the least Int, in any
base and with or without a space after the `-`:

```frost
[-9223372036854775808, - 9223372036854775808, -0x8000000000000000, type(-9223372036854775808)]
#= {result: [-9223372036854775808, -9223372036854775808, -9223372036854775808, 'Int']}
```

The negated literal works wherever an operand goes, including in parentheses and after a binary
operator:

```frost
[(-9223372036854775808), 1 + -9223372036854775808]
#= {result: [-9223372036854775808, -9223372036854775807]}
```

It is a pattern too ([`lang.patterns`]):

```frost
def least = 0 - 9223372036854775807 - 1
match least { -9223372036854775808 => 'least', _ => 'other' }
#= {result: 'least'}
```

The magnitude is accepted only as the whole operand of a unary `-`. A call, index, field
access, or `@` after it takes the magnitude alone, as in "Numeric literals" above. So do
parentheses around it, and a binary `-` before it. Each of these is the compile error "Int
literal out of range":

```rejected-frost
-(9223372036854775808)
-9223372036854775808 @ to_string()
-9223372036854775808.field
-9223372036854775808[0]
0 - 9223372036854775808
```

A line that begins with `.` or `@` continues the expression before it ([`lang.lexical`]), so
one after the least Int takes the magnitude too, and is the same error:

```rejected-frost
def x = -9223372036854775808
    .field
```

### A point after a number

A point after a number reads as a field access ([`lang.expressions`]) wherever it cannot
continue the number. The field access compiles, and raises an error when it runs, since a
number is not a Map:

- A point followed by a name: `1.x`, and also `1.e`, where `e` has no exponent digits. (With
  digits, `1.e3` is a malformed Float, as above. After a name, `x.e3` is an ordinary field
  access.)
- A point followed by a separator: `1._5` is a field access to `_5` on the Int `1`.
- A second point: in `1.5.e3`, the Float `1.5` is complete, and `.e3` is a field access on it.

```frost
1._5
#= {raises: 'cannot index'}
```

A point followed by a digit always begins a Float. So `.1` after a name is a Float, not a
numeric field: `xs.1` is two operands with nothing between them. It is rejected with help to
index with brackets, `xs[0]`:

```rejected-frost
def xs = [10, 20]
xs.1
```

## Int overflow

Int arithmetic never wraps. An operation whose exact result is outside the Int range raises
an error, "Int overflow", naming the operation:

```frost
9223372036854775807 + 1
#= {raises: 'Int overflow: 9223372036854775807 + 1'}
```

The operators that can overflow are:

| Operation | Overflows when |
|---|---|
| `a + b`, `a - b`, `a * b` | the exact result is outside the range |
| `-a` | `a` is the least Int |
| `a / b` | `a` is the least Int and `b` is `-1` |

The remainder `%` never overflows: the least Int `%` `-1` is `0`, as for any Int. (The
operators themselves, including how `/` and `%` round, are on [`lang.operators`].)

```frost
def least = -9223372036854775808
[least % -1, least + 1, 9223372036854775806 + 1]
#= {result: [0, -9223372036854775807, 9223372036854775807]}
```

```frost
def least = -9223372036854775808
-least
#= {raises: 'Int overflow: -(-9223372036854775808)'}
```

```frost
-9223372036854775808 / -1
#= {raises: 'Int overflow'}
```

An overflow raises where it happens. A later step that would bring the value back into range
is never reached:

```frost
def greatest = 9223372036854775807
greatest + 1 - 1
#= {raises: 'Int overflow: 9223372036854775807 + 1'}
```

Overflow raises wherever the operation runs: through bindings and function calls, in
interpolations, guards, value patterns, recursion, and the functions passed to globals such as
[`global@reduce`]. Catching an error is on [`lang.errors`].

A [`std.math`] function whose Int result would be outside the range raises an error too, such
as "Function std.math.pow has no Int result for 2, 63":

```frost
def math = import('std.math')
math.abs(-9223372036854775808)
#= {raises: 'no Int result'}
```

```frost
defn factorial(n) -> if n <= 1: 1 else: n * factorial(n - 1)
factorial(20)
#= {result: 2432902008176640000}
```

```frost
defn factorial(n) -> if n <= 1: 1 else: n * factorial(n - 1)
factorial(21)
#= {raises: 'Int overflow: 21 * 2432902008176640000'}
```

An overflowing expression of literals alone compiles too, and raises when it runs:

```frost
if false: 9223372036854775807 + 1
else: 'never ran'
#= {result: 'never ran'}
```

For wrapping arithmetic, [`std.bits`] provides [`std.bits.wrapping_add`],
[`std.bits.wrapping_sub`], [`std.bits.wrapping_mul`], and [`std.bits.wrapping_neg`], which
wrap around the range instead of raising:

```frost
def bits = import('std.bits')
[bits.wrapping_add(9223372036854775807, 1), bits.wrapping_neg(-9223372036854775808)]
#= {result: [-9223372036854775808, -9223372036854775808]}
```

## Float arithmetic

Float arithmetic follows IEEE 754: each operation rounds its exact result to the nearest Float.
The rounding is visible to `==`, which compares the rounded values exactly:

```frost
[0.1 + 0.2, 0.1 + 0.2 == 0.3, 0.5 + 0.25 == 0.75]
#= {result: [0.30000000000000004, false, true]}
```

A result that rounds to a value too large to be finite raises the error "Frost Float cannot be
NaN or Infinity":

```frost
1.7976931348623157e308 * 2.0
#= {raises: 'NaN or Infinity'}
```

A result past the greatest Float only before rounding is no error. Adding a small Float to the
greatest Float rounds back to it:

```frost
1.7976931348623157e308 + 1.0
#= {result: 1.7976931348623157e308}
```

As with Ints, a chain raises at the step that overflows, even when a later step would bring
the value back into range:

```frost
1e308 + 1e308 - 1e308
#= {raises: 'NaN or Infinity'}
```

Division by zero, and the remainder `%`, which takes no Float, are on [`lang.operators`].

A result too small to represent rounds to zero, an ordinary Float, rather than raising. A
result below the smallest normal Float, but above zero, is kept as a subnormal value rather
than flushed to zero:

```frost
def smallest_normal = 2.2250738585072014e-308
[5e-324 / 2.0, smallest_normal / 4.0, smallest_normal / 4.0 * 4.0]
#= {result: [0.0, 5.562684646268003e-309, 2.2250738585072014e-308]}
```

## Signed zero

A Float zero has a sign: `-0.0` and `0.0` are distinct values. They are unequal by `==`, yet
they order as equal. Neither is less than the other:

```frost
[-0.0 == 0.0, -0.0 != 0.0, -0.0 < 0.0, -0.0 <= 0.0, 0.0 <= -0.0]
#= {result: [false, true, false, true, true]}
```

Arithmetic signs its zeros as IEEE 754 does. Negating `0.0` gives `-0.0`. A zero product or
quotient with one negative operand is `-0.0`, even when the zero is the Int `0`, which first
becomes the Float `0.0` (see "Int and Float together" below):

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

A negative zero keeps its sign wherever it goes, inside an Array or a Map as anywhere else,
and its String form shows the sign:

```frost
def zeros = [0.0 * 1.0, 0.0 * -1.0]
def m = {zero: 0.0 * -1.0}
[to_string(zeros[0]), to_string(zeros[1]), to_string(m.zero), to_string(-0.0)]
#= {result: ['0.0', '-0.0', '-0.0', '-0.0']}
```

The two zeros are distinct Map keys ([`lang.types.collections`]). A `-0.0` pattern does not
match `0.0` ([`lang.patterns`]). Both zeros are truthy, as every number is
([`lang.expressions`]).

## Int and Float together

### Equality and ordering

An Int never equals a Float, even of the same value, while ordering compares the two by exact
value ([`lang.operators`]). Int and Float Map keys are distinct ([`lang.types.collections`]).

### Mixed arithmetic

In mixed arithmetic ([`lang.operators`]), the Int becomes the nearest Float, and then the Float
operation runs and rounds.

Converting an Int past `9007199254740992` to a Float can round it, before the operation
rounds again. So adding `0.0` to an Int can change its value, and the result can order apart
from the Int:

```frost
def past_exact = 9007199254740993
[past_exact + 0.0, past_exact + 0.0 < past_exact, past_exact + 0.5]
#= {result: [9007199254740992.0, true, 9007199254740992.0]}
```

Mixed arithmetic is Float arithmetic, so it never overflows the Int range: the greatest Int
plus `1.0` is a Float past it. Each operation is typed by its own two operands, left to right,
never by a Float elsewhere in the expression. In `greatest + 1 + 0.5`, the Int sum overflows
before the Float joins it. Grouping so that the Float joins first, `greatest + (1 + 0.5)`,
avoids the overflow. Likewise, `7 / 2 * 1.0` divides two Ints, truncating, before the Float
joins:

```frost
def greatest = 9223372036854775807
[greatest + 1.0, greatest + (1 + 0.5), 7 / 2 * 1.0, 7 * 1.0 / 2]
#= {result: [9223372036854775808.0, 9223372036854775808.0, 3.0, 3.5]}
```

```frost
def greatest = 9223372036854775807
greatest + 1 + 0.5
#= {raises: 'Int overflow: 9223372036854775807 + 1'}
```

[`global@to_int`] and [`global@to_float`] convert between the two types explicitly
([`lang.types`]).

## Habits from other languages

Several number forms from other languages do not exist in Frost:

- There are no type suffixes: `10n`, `1L`, `10i64`, and `1.5f` are errors, each a number
  followed by a name.
- A comma does not group digits: `1,000` is an error where nothing can follow a comma, and
  two elements where one can (see below). A digit separator groups digits instead: `1_000`.
- There are no NaN or infinity literals: `NaN`, `inf`, and `Infinity` are ordinary names, not
  defined unless bound.

```rejected-frost
10n
1.5f
1,000
```

Where a comma separates elements, as in an Array or a call's arguments, `1,000` is no error
but two elements: `1`, and `000`, which is `0`:

```frost
[1,000]
#= {result: [1, 0]}
```

Other habits are covered above: octal-looking leading zeros under "Decimal Int literals", a
trailing point under "Float literals", hexadecimal Floats under "Based Int literals", and
wrapping arithmetic under "Int overflow".
