# Operators

Frost's operators cover arithmetic, concatenation and merge with `+`, equality and ordering, and logic with `and`, `or`, and `not`.
This page gives their precedence, what each does with every type of operand, and the errors each raises.

## Precedence

Precedence decides how operators group with their operands.
The operators, tightest first:

| Operators | Kind | Grouping |
|---|---|---|
| `f(x)`, `x[k]`, `x.name`, `x @ f()` | postfix: call, index, field access, threading | left to right |
| `-x`, `not x` | prefix | right to left |
| `*`, `/`, `%` | multiplicative | left to right |
| `+`, `-` | additive | left to right |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | comparison | do not chain |
| `and` | logical | left to right |
| `or` | logical | left to right |

Each comparison below is true:

```frost
[
    1 + 2 * 3 == 1 + (2 * 3),
    10 - 3 - 2 == (10 - 3) - 2,
    12 / 6 / 2 == (12 / 6) / 2,
    (1 + 2 < 4) == ((1 + 2) < 4),
    (true or false and false) == (true or (false and false)),
]
#= {result: [true, true, true, true, true]}
```

Postfix operators bind tighter than prefix ones, so a prefix operator applies to the whole postfix chain:

```frost
def xs = [3, 4]
[-xs[0], not xs[0]]
#= {result: [-3, false]}
```

Prefix operators nest right to left: `- -x` is `-(-x)`, and `not not x` is `not (not x)`.

```frost
def x = 5
[- -x, not not x]
#= {result: [5, true]}
```

Two minus signs with no space between them, as in `--x` or `a--b`, are still separate `-` operators: Frost has no `--` decrement.
They draw a warning that says so, suggesting a space between them, as in `- -x` or `a - -b` (see [`lang.errors`] for warnings).

`not` binds tighter than arithmetic and comparison.
`not a == b` is `(not a) == b`, and `not a + b` adds to a Bool:

```frost
not 1 == false
#= {result: true}
```

```frost
not 1 + 1
#= {raises: 'Bool + Int'}
```

To negate a comparison, parenthesize it: `not (a == b)`, or write `a != b`.

A lambda's body (see [`lang.functions`]) and an `if` expression's final branch (see [`lang.expressions`]) extend as far right as they can, taking every operator after them.

[`lang.expressions`] covers parentheses, which override precedence, and evaluation order, which precedence does not decide.

A binary operator needs an operand on each side.
A leading or trailing binary operator is rejected with "expected an expression".
There is no unary `+`:

```rejected-frost
+1
```

[`lang.lexical`] gives the rules for continuing an expression across lines.

## Arithmetic

The arithmetic operators take Int and Float operands:

| Operator | Meaning |
|---|---|
| `a + b` | addition |
| `a - b` | subtraction |
| `a * b` | multiplication |
| `a / b` | division |
| `a % b` | remainder, Int operands only |
| `-a` | negation |

Two Int operands give an Int.
`+`, `-`, `*`, or `/` with a Float operand gives a Float: an Int operand is converted to a Float first.
[`lang.types.numbers`] says how that conversion rounds and what a Float can hold.

```frost
[1 + 2, 2 * 1.5, 3 - 1.0, 7.0 / 2, 6 / 3.0]
#= {result: [3, 3.0, 2.0, 3.5, 2.0]}
```

Int arithmetic never wraps: a result outside the Int range raises an error.
[`lang.types.numbers`] covers overflow, and the Float results that raise.

### Division

`/` on two Ints is Int division: the result is an Int, truncated toward zero.
With a Float operand, `/` is true division.

```frost
[7 / 2, -7 / 2, 6 / 3, 7 / 2.0, 7.0 / 2]
#= {result: [3, -3, 2, 3.5, 3.5]}
```

Division by zero raises an error, whether the divisor is the Int `0`, `0.0`, or `-0.0`:

```frost
1.0 / 0
#= {raises: 'division by zero'}
```

### Remainder

`a % b` is the remainder of the Int division `a / b`.
It takes the sign of the dividend, the left operand, so that `(a / b) * b + a % b` is `a`:

```frost
[7 % 3, -7 % 3, 7 % -3, 2 % 5, (-7 / 2) * 2 + -7 % 2]
#= {result: [1, -1, 1, 2, -7]}
```

So `x % 2 == 1` is `false` for a negative odd `x`, whose remainder is `-1`.
`x % 2 != 0` is `true` for every odd Int:

```frost
def xs = [-3, -2, -1, 0, 1, 2, 3]
[xs @ filter($($ % 2 == 1)), xs @ filter($($ % 2 != 0))]
#= {result: [[1, 3], [-3, -1, 1, 3]]}
```

Both operands must be Ints.
A Float operand raises an error, even a whole one:

```frost
4.0 % 2
#= {raises: 'Float % Int'}
```

A remainder by zero raises an error:

```frost
5 % 0
#= {raises: 'modulus by zero'}
```

### Negation

`-x` negates an Int or a Float.
Any other operand raises an error:

```frost
-'a'
#= {raises: 'cannot negate value of type String'}
```

Negating the least Int overflows, and negating `0.0` gives `-0.0`; see [`lang.types.numbers`].

### Type errors

A binary arithmetic operator applied to operands it does not take raises an error naming both types.
Apart from an Int meeting a Float, no operand is converted implicitly: `'a' + 1` raises.

```frost
'total: ' + 1
#= {raises: 'cannot add incompatible types: String + Int'}
```

[`global@to_string`] makes a String of a number:

```frost
'total: ' + to_string(1)
#= {result: 'total: 1'}
```

Both operands are evaluated before the operator checks their types.
An error raised while evaluating an operand comes first, the left operand's before the right's:

```frost
'a' + (1 / 0)
#= {raises: 'division by zero'}
```

```frost
('a' + 1) * (1 / 0)
#= {raises: 'String + Int'}
```

### Operators Frost lacks

Frost has no exponent, floor division, increment, compound assignment, or bitwise operators.
Each is rejected, and the error suggests what to write instead:

| Written | Instead |
|---|---|
| `a ** b` | [`std.math.pow`] |
| `a ^ b` | [`std.math.pow`] for a power, or [`std.bits.bxor`] for exclusive or; the help names both |
| `a // b` | `a / b`, which on two Ints truncates toward zero |
| `x++`, `x--`, `x += 1`, `x -= 1`, and the like | `def` a new name for the result (see [`lang.bindings`]) |
| `a & b` | [`std.bits.band`] for bitwise and, or `a and b` for logical and; the help names both |
| `a \| b` | [`std.bits.bor`] for bitwise or, or `a or b` for logical or; the help names both |
| `~a` | [`std.bits.bnot`] |
| `a << n`, `a >> n` | [`std.bits.shift_left`], [`std.bits.shift_right_arithmetic`], [`std.bits.shift_right_logical`] |

```frost
def math = import('std.math')
math.pow(2, 10)
#= {result: 1024}
```

## Concatenation and merge

`+` joins two Strings, two Bytes, or two Arrays, left operand first:

```frost
['foo' + 'bar', x'01' + x'ff02', [1, 2] + [3, [4]]]
#= {result: ['foobar', x'01ff02', [1, 2, 3, [4]]]}
```

The join is shallow: an Array operand's elements become the result's elements, and an element that is itself an Array stays one element.

`+` on two Maps merges them: the result holds every entry of both, and where both have a key, the right operand's value wins.

```frost
{a: 1, b: 2} + {b: 3, c: 4}
#= {result: {a: 1, b: 3, c: 4}}
```

The merge is shallow: a value under a shared key is replaced whole, never merged.

```frost
{a: {x: 1, y: 2}} + {a: {x: 10}}
#= {result: {a: {x: 10}}}
```

[`global@deep_merge`] merges nested Maps.

Both operands must have the same type, one of these four.
A String and Bytes, an Array and an element, or any operand of another type raises an error:

```frost
[1, 2] + 3
#= {raises: 'Array + Int'}
```

```frost
'a' + x'61'
#= {raises: 'String + Bytes'}
```

To add one element to an Array, wrap it: `xs + [x]`.
As with every operator, neither operand changes (see [`lang.types`]).

`*` does not repeat: `'ab' * 2` raises an error, as does `[1] * 2`.
[`global@tile`] repeats the contents of a String, Bytes, or Array, and [`global@repeat`] makes an Array of copies of one value:

```frost
[tile('ab', 2), tile([1, 2], 2), repeat([1], 2)]
#= {result: ['abab', [1, 2, 1, 2], [[1], [1]]]}
```

`++` and `..` are not operators; both are rejected, with help to join with `+`.

## Equality

`a == b` is `true` when `a` and `b` are equal, and `false` otherwise.
`a != b` is its negation.
Equality takes any two values and never raises an error of its own.

Equality is strict and structural:

| Values | Equal when |
|---|---|
| Of different types | never: `3 == 3.0`, `'a' == x'61'`, and `null == false` are all `false` |
| Null | always: `null == null` |
| Bool, Int, String, Bytes | they are the same value; String and Bytes compare character by character and octet by octet |
| Float | they are the same value; `-0.0` and `0.0` are unequal (see [`lang.types.numbers`]) |
| Array | they have the same length and their elements are equal pair by pair, in order |
| Map | they have the same keys and their values are equal key by key |
| Function | they are the same Function |
| Opaque | they are the same Opaque, or the module that makes them defines them as equal |

The rule holds at every depth: elements and values are compared by this same equality.
A Map entry whose value is `null` is a present entry, so `{a: null}` and `{}` are unequal.
A Map key of one type never matches a key of another ([`lang.types.collections`]): `{[1]: 'a'} != {[1.0]: 'a'}`.

```frost
[
    3 == 3.0,
    'a' == x'61',
    [1, 2] == [1, 2],
    [1] == [1.0],
    [] == {},
    {a: 1, b: 2} == {b: 2, a: 1},
    {a: null} == {},
]
#= {result: [false, false, true, false, false, true, false]}
```

### Function equality

Function equality is identity.
A Function equals itself, however it is reached: through another name, an element, an entry, or a call that returns it.
Each evaluation of a lambda makes a new Function, unequal to every other, even one with the same code and the same captured values.

```frost
def f = fn x -> x + 1
def g = f
defn make() -> fn x -> x
[
    f == g,
    [f] == [g],
    {k: f}.k == f,
    f == (fn x -> x + 1),
    make() == make(),
    len == len,
]
#= {result: [true, true, true, false, false, true]}
```

[`lang.functions`] covers lambdas and what they capture.

### Opaque equality

An Opaque equals itself.
Whether two different Opaques are equal is up to the module or host that makes them.
Some kinds of Opaque compare by what they hold; any other Opaque equals only itself.
Opaques of two different kinds are never equal.
For example, [`std.math.special_float`] makes Opaques that are equal when they hold the same special Float:

```frost
def math = import('std.math')
[
    math.special_float('nan') == math.special_float('NaN'),
    math.special_float('inf') == math.special_float('-inf'),
]
#= {result: [true, false]}
```

### Spellings Frost rejects

Equality is `==` and inequality is `!=`.
`===`, `!==`, `<>`, and `~=` are rejected, with help naming the right operator.
So is a single `=` in a condition, which is not a comparison:

```rejected-frost
def x = 1
if x = 1: 'one'
```

The error's help says "Frost's equality is `==`".

## Ordering

`<`, `<=`, `>`, and `>=` compare two values by order and give a Bool.
These types are orderable:

| Type | Order |
|---|---|
| Int and Float | by numeric value, Int against Float exactly |
| String | code point by code point; case matters, and a prefix orders before a longer String |
| Bytes | octet by octet, each an unsigned number; a prefix orders before longer Bytes |
| Array | lexicographically, element by element |

```frost
[
    3 < 3.5,
    'foo' > 'bar',
    'Z' < 'a',
    'a' < 'aa',
    x'7f' < x'80',
    [1, 2] < [1, 3],
    [1, 2] < [1, 2, 3],
]
#= {result: [true, true, true, true, true, true, true]}
```

An Int and a Float compare exactly, with no rounding: near zero, at the ends of the Int range, and past the range where a Float holds every Int:

```frost
[
    9007199254740993 > 9007199254740992.0,
    9007199254740992 <= 9007199254740992.0,
    9223372036854775807 < 9223372036854775808.0,
    0 < 5e-324,
]
#= {result: [true, true, true, true]}
```

Null, Bool, Map, Function, and Opaque are not orderable: ordering two values of one of these types raises an error.

```frost
true < false
#= {raises: 'type Bool is not orderable'}
```

Values of two different types order only if both are numbers.
Any other pair raises an error, such as an Int and a String, a String and Bytes, or an Array and a number:

```frost
1 < '1'
#= {raises: 'cannot compare incompatible types: Int and String'}
```

### Equality and ordering across Int and Float

Ordering compares numbers by value, while equality also compares their types.
So an Int and a Float of the same value order as equal but are unequal: `1 <= 1.0` and `1 >= 1.0` are both `true`, while `1 == 1.0` is `false`.
So do `-0.0` and `0.0`; see [`lang.types.numbers`].

```frost
[1 <= 1.0, 1 >= 1.0, 1 < 1.0, 1 == 1.0]
#= {result: [true, true, false, false]}
```

[`global@sorted`] orders an Array by these rules.

### Array ordering

Two Arrays order by their deciding pair: the first pair of elements at the same position that do not order as equal.
A pair orders as equal if its elements are equal by `==`, are numbers of the same value, or are Arrays that order as equal.
If every pair orders as equal, the shorter Array orders first; Arrays of the same length order as equal.

```frost
[
    [2] > [1, 100],
    [] < [0],
    [1, 'x'] < [1.0, 'y'],
    [[1, 2], 3] < [[1, 3], 0],
    [[1], 'x'] < [[1.0], 'y'],
]
#= {result: [true, true, true, true, true]}
```

Only the deciding pair must be orderable.
Equal elements are passed over even when they are not orderable.
Elements after the deciding pair are never compared:

```frost
[[null, 1] < [null, 2], [{a: 1}] <= [{a: 1}], [1, null] < [2, 'x']]
#= {result: [true, true, true]}
```

A deciding pair that cannot be ordered raises an error:

```frost
[1, 2] < [1, 'foo']
#= {raises: 'Int and String'}
```

### Spellings Frost rejects

Less than or equal is `<=`, not `=<`.
`=<` is rejected, with help that reads "Frost's less-than-or-equal is `<=`".
[`lang.lexical`] covers typographic signs, such as the single-character less-than-or-equal sign, and spaced operator characters such as `< =`.

## Comparisons do not chain

Comparison operators neither chain nor mix.
`a < b < c`, `a == b == c`, and `a < b == c` are rejected with "comparison operators cannot chain or mix", and a label suggests joining the comparisons with `and`:

```rejected-frost
def x = 2
1 < x < 3
```

```frost
def x = 2
1 < x and x < 3
#= {result: true}
```

To compare the Bool result of a comparison, parenthesize the comparison:

```frost
(1 < 2) == true
#= {result: true}
```

A parenthesized comparison is a Bool, so ordering it against a number raises an error, as for any two values of different types that are not both numbers:

```frost
(1 < 2) < 3
#= {raises: 'Bool and Int'}
```

## Logical operators

`and`, `or`, and `not` decide by truthiness, which [`lang.expressions`] defines.

### The `and` and `or` operators

`a and b` gives `a` if `a` is falsy, and `b` otherwise.
`a or b` gives `a` if `a` is truthy, and `b` otherwise.
Each gives the deciding operand's own value, not a Bool:

```frost
[null or 'default', false or 0, 42 and 'yes', 0 and 1, false or null]
#= {result: ['default', 0, 'yes', 1, null]}
```

Both short-circuit.
The left operand is always evaluated; the right operand is evaluated only when the left does not decide the result.
An error in a right operand that is not evaluated is never raised:

```frost
[null and 1 / 0, 1 or 1 / 0]
#= {result: [null, 1]}
```

```frost
true and 1 / 0
#= {raises: 'division by zero'}
```

A right operand that is not evaluated is still compiled, so a name in it must be defined (see [`lang.bindings`]).

A chain stops at its first deciding operand: an `and` chain at its first falsy operand, an `or` chain at its first truthy one.
If none decides, the chain gives its last operand.
Grouping a chain of one operator differently does not change its result.

```frost
[1 and null and 3, 1 and 2 and 3, null or false or 7, null or false]
#= {result: [null, 3, 7, false]}
```

`and` binds tighter than `or`, and both bind looser than comparison, so a condition joins comparisons without parentheses:

```frost
def n = 5
[n > 0 and n < 10, n < 0 or n > 3 and n != 4, (n < 0 or n > 3) and n != 5]
#= {result: [true, true, false]}
```

`x or default` supplies a default for a value that may be `null`.
`c and a or b` reads as a conditional, giving `a` if `c` is truthy and `b` otherwise.
It works only while `a` is truthy: a falsy `a` falls through to `b`.
An `if` expression has no such gap (see [`lang.expressions`]).

```frost
def c = true
[c and 'yes' or 'no', c and false or 'no', if c: false else: 'no']
#= {result: ['yes', 'no', false]}
```

### The `not` operator

`not x` gives `true` if `x` is falsy, and `false` if it is truthy.
It takes a value of any type, and always gives a Bool:

```frost
[not null, not false, not 0, not '', not [], not not 'x']
#= {result: [true, true, false, false, false, true]}
```

`not` is a prefix operator only: `a not b` is rejected.
It cannot negate a pattern or a type constraint ([`lang.patterns`] shows how to exclude a type).

[`global@inv`] makes a function that gives `not` of another function's result, as in `filter(xs, inv(is_null))`.

### Spellings Frost rejects

The logical operators are words.
Each of these is rejected, with help naming what to write:

| Written | Instead |
|---|---|
| `a && b` | `a and b` |
| `a \|\| b` | `a or b` |
| `!a` | `not a` |
| `a ?? b`, `a ?: b` | `a or b`, which gives `b` when `a` is `null` or `false` |
| `x in xs`, `x not in xs` | [`global@contains`], or [`global@has`] for a Map key |

`a & b` and `a | b` are in the table under "Operators Frost lacks": their help names both the logical operator and the bitwise function.

`|` is valid only between the alternatives of a pattern (see [`lang.patterns`]).

## Operators as functions

An operator is not a function, and cannot be written as one: `(+)` is rejected, with help naming its global.
An operator with one operand in place of a function, as in `(+ 1)` or `xs @ map(* 2)`, is rejected too; its help suggests an abbreviated lambda (see [`lang.functions`]):

```rejected-frost
def xs = [1, 2, 3]
xs @ map(* 2)
```

```frost
def xs = [1, 2, 3]
xs @ map($($ * 2))
#= {result: [2, 4, 6]}
```

Each binary operator but `and` and `or` has a global that computes the same result:

| Operator | Global |
|---|---|
| `+` | [`global@plus`] |
| `-` | [`global@minus`] |
| `*` | [`global@times`] |
| `/` | [`global@divide`] |
| `%` | [`global@mod`] |
| `==` | [`global@equal`] |
| `!=` | [`global@not_equal`] |
| `<` | [`global@less_than`] |
| `<=` | [`global@less_than_or_equal`] |
| `>` | [`global@greater_than`] |
| `>=` | [`global@greater_than_or_equal`] |

```frost
[reduce([1, 2, 3], plus), 2 @ times(3), less_than_or_equal(1, 1.0)]
#= {result: [6, 6, true]}
```

## Ranges

There is no range operator: `a..b` is rejected.
[`global@range`] makes an Array of Ints:

```frost
range(1, 4)
#= {result: [1, 2, 3]}
```
