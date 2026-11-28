# Operators

Frost's operators do arithmetic, join and merge values with `+`, compare values for equality and order, and combine conditions with `and`, `or`, and `not`.
This page gives their precedence, what each operator does with each type of operand, and when it raises an error.

## Precedence

Precedence decides how operators group with their operands.
The operators, from tightest to loosest:

| Operators | Kind | Grouping |
|---|---|---|
| `f(x)`, `x[k]`, `x.name`, `x @ f()` | postfix: call, index, field access, threading | left to right |
| `-x`, `not x` | prefix | right to left |
| `*`, `/`, `%` | multiplicative | left to right |
| `+`, `-` | additive | left to right |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | comparison | do not chain |
| `and` | logical | left to right |
| `or` | logical | left to right |

Threading, written `x @ f(y)`, calls `f(x, y)`; [`lang.expressions`] covers it.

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

`not` binds tighter than arithmetic and comparison.
So `not a == b` means `(not a) == b`, not `not (a == b)`.
The two give different results here:

```frost
[not 1 == true, not (1 == true)]
#= {result: [false, true]}
```

In the same way, `not a + b` means `(not a) + b`.
That adds a number to a Bool, which raises an error:

```frost
not 1 + 1
#= {raises: 'Bool + Int'}
```

To negate a comparison, put it in parentheses, as in `not (a == b)`, or write `a != b`.

A lambda's body (see [`lang.functions`]) and the last branch of an `if` expression (see [`lang.expressions`]) reach as far right as they can.
Every operator after them belongs to that body or branch.
Here, `+ 10` belongs to the `else` branch, unless the `if` expression is in parentheses:

```frost
[
    if true: 1 else: 2 + 10,
    (if true: 1 else: 2) + 10,
]
#= {result: [1, 11]}
```

Parentheses override precedence.
Precedence does not decide evaluation order; [`lang.expressions`] covers both.

Outside brackets, an expression cannot break across lines at an arithmetic, comparison, or logical operator.
A line that ends with one is an error, and a line that starts with one does not continue the line before it.
[`lang.lexical`] gives the rules for line breaks, including how brackets let an expression span lines.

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
If either operand of `+`, `-`, `*`, or `/` is a Float, the result is a Float: the Int operand is converted to a Float first.

```frost
[1 + 2, 2 * 1.5, 3 - 1.0, 7.0 / 2, 6 / 3.0]
#= {result: [3, 3.0, 2.0, 3.5, 2.0]}
```

[`lang.types.numbers`] says how that conversion rounds and what a Float can hold.

Int arithmetic never wraps around: a result outside the Int range raises an error.
A Float is always finite, so a Float result that would be infinite raises an error too.
[`lang.types.numbers`] covers both.

### Division

`/` on two Ints is Int division: the result is an Int, rounded toward zero.
With a Float operand, `/` is Float division.

```frost
[7 / 2, -7 / 2, 6 / 3, 7 / 2.0, 7.0 / 2]
#= {result: [3, -3, 2, 3.5, 3.5]}
```

Dividing by zero raises an error, whether the zero is `0`, `0.0`, or `-0.0`:

```frost
1.0 / 0
#= {raises: 'by zero'}
```

### Remainder

`a % b` is the remainder of the Int division `a / b`.
The remainder has the sign of the left operand, so `(a / b) * b + a % b` always equals `a`:

```frost
[
    7 % 3,
    -7 % 3,
    7 % -3,
    2 % 5,
    (-7 / 2) * 2 + -7 % 2,
]
#= {result: [1, -1, 1, 2, -7]}
```

So `x % 2 == 1` is `false` for a negative odd `x`, because its remainder is `-1`.
To test for an odd Int, write `x % 2 != 0`:

```frost
def xs = [-3, -2, -1, 0, 1, 2, 3]
[xs @ filter($($ % 2 == 1)), xs @ filter($($ % 2 != 0))]
#= {result: [[1, 3], [-3, -1, 1, 3]]}
```

Both operands must be Ints.
A Float operand raises an error, even a whole number such as `4.0`:

```frost
4.0 % 2
#= {raises: 'Float % Int'}
```

A remainder by zero raises an error:

```frost
5 % 0
#= {raises: 'by zero'}
```

### Negation

`-x` negates an Int or a Float:

```frost
def x = 5
def y = 2.5
[-x, -y]
#= {result: [-5, -2.5]}
```

Negating any other type raises an error:

```frost
-'a'
#= {raises: 'negate'}
```

Negating the smallest Int overflows, and negating `0.0` gives `-0.0`; see [`lang.types.numbers`].

Frost has no unary `+`: write `1`, not `+1`.

### Type errors

An arithmetic operator raises an error when an operand has a type it does not take.
Frost never converts an operand to another type, except an Int used with a Float.
So adding a number to a String raises an error:

```frost
'total: ' + 1
#= {raises: 'String + Int'}
```

[`global@to_string`] turns a number into a String:

```frost
'total: ' + to_string(1)
#= {result: 'total: 1'}
```

Both operands are evaluated before the operator checks their types.
So an error inside an operand comes before the type error:

```frost
'a' + (1 / 0)
#= {raises: 'by zero'}
```

The left operand is evaluated before the right one, so an error in the left operand comes first:

```frost
('a' + 1) * (1 / 0)
#= {raises: 'String + Int'}
```

## Concatenation and merge

`+` joins two Strings, two Bytes, or two Arrays, left operand first.
(`x'...'` is a Bytes literal; see [`lang.types.text`].)

```frost
['foo' + 'bar', x'01' + x'ff02', [1, 2] + [3, [4]]]
#= {result: ['foobar', x'01ff02', [1, 2, 3, [4]]]}
```

The join is shallow: each element of an Array operand becomes an element of the result.
An element that is itself an Array stays one element.

`+` on two Maps merges them.
The result holds every entry of both Maps.
Where both Maps have the same key, the right operand's value wins:

```frost
{a: 1, b: 2} + {b: 3, c: 4}
#= {result: {a: 1, b: 3, c: 4}}
```

The merge is shallow: a value under a shared key is replaced whole, not merged.

```frost
{a: {x: 1, y: 2}} + {a: {x: 10}}
#= {result: {a: {x: 10}}}
```

[`global@deep_merge`] merges nested Maps.

Both operands must have the same type: two Strings, two Bytes, two Arrays, or two Maps.
`+` does not mix these types.
For example, an Array and a single element raise an error, and so do a String and Bytes:

```frost
[1, 2] + 3
#= {raises: 'Array + Int'}
```

```frost
'a' + x'61'
#= {raises: 'String + Bytes'}
```

To add one element to an Array with `+`, wrap the element in an Array: `xs + [x]`.
As with every operator, neither operand changes (see [`lang.types`]).

`*` does not repeat: `'ab' * 2` and `[1] * 2` raise an error.
[`global@tile`] repeats the contents of a String, Bytes, or Array, and [`global@repeat`] makes an Array of copies of one value:

```frost
['ab' @ tile(2), [1, 2] @ tile(2), repeat([1], 2)]
#= {result: ['abab', [1, 2, 1, 2], [[1], [1]]]}
```

## Equality

`a == b` is `true` when `a` and `b` are equal, and `false` otherwise.
`a != b` is the opposite.
`==` and `!=` accept any two values and never raise an error.
(Evaluating an operand can still raise one.)

Values of different types are never equal: `3 == 3.0`, `'a' == x'61'`, and `null == false` are all `false`.
Two values of the same type are equal as follows:

| Type | Equal when |
|---|---|
| Null | always: `null == null` |
| Bool, Int, String, Bytes | they are the same value; Strings compare character by character, and Bytes octet by octet |
| Float | they are the same value; `-0.0` and `0.0` are not equal (see [`lang.types.numbers`]) |
| Array | they have the same length, and the elements at each position are equal |
| Map | they have the same keys, and the values under each key are equal |
| Function | they are the same Function (see Function equality, below) |
| Opaque | they are the same Opaque, or the module or host that makes them defines them as equal (see Opaque equality, below) |

Elements and Map values are compared with this same equality, at every depth.
A Map entry whose value is `null` is still an entry, so `{a: null}` and `{}` are not equal.
Keys of different types are different keys ([`lang.types.collections`]), so `{[1]: 'a'} != {[1.0]: 'a'}`.

Each comparison below shows one of these rules:

```frost
[
    3 == 3.0,
    'a' == x'61',
    [1, 2] == [1, 2],
    [1] == [1.0],
    [] == {},
    {a: 1, b: 2} == {b: 2, a: 1},
    {a: null} == {},
    {[1]: 'a'} == {[1.0]: 'a'},
]
#= {result: [false, false, true, false, false, true, false, false]}
```

A single `=` is not a comparison: it appears only in `def`.
Writing `=` in a condition is a common mistake:

```rejected-frost
def x = 1
if x = 1: 'one'
```

Write `if x == 1: 'one'` instead.

### Function equality

A Function equals itself, and no other Function.
It equals itself however it is reached: through another name, an Array element, a Map entry, or a call that returns it:

```frost
def f = fn x -> x + 1
def g = f
defn pick() -> f

[
    f == g,
    [f] == [g],
    {k: f}.k == f,
    pick() == f,
    len == len,
]
#= {result: [true, true, true, true, true]}
```

Each time a lambda is evaluated, it makes a new Function.
That Function is unequal to every other, even one with the same code and the same captured values:

```frost
def f = fn x -> x + 1
defn make() -> fn x -> x

[f == (fn x -> x + 1), make() == make()]
#= {result: [false, false]}
```

[`lang.functions`] covers lambdas and what they capture.

### Opaque equality

An Opaque is a value that a host or a module makes.
A script can pass it along, but cannot look inside it (see [`lang.types`]).

An Opaque equals itself.
A module or host can make its own kinds of Opaque, and decides how two separate Opaques of one kind compare.
They may be equal when they hold the same thing, or each may equal only itself.
Opaques of two different kinds are never equal.
For example, [`std.math.special_float`] makes Opaques that are equal when they are indistinguishable, which is when they hold the same value.
Two infinities made separately are equal, but positive and negative infinity are not:

```frost
def math = import('std.math')

def infinity = math.special_float('inf')
def negative_infinity = math.special_float('-inf')

[
    infinity == math.special_float('inf'),
    infinity == negative_infinity,
]
#= {result: [true, false]}
```

## Ordering

`<`, `<=`, `>`, and `>=` compare two values by order and give a Bool.
These types have an order:

| Type | Order |
|---|---|
| Int and Float | by numeric value, Int against Float exactly |
| String | code point by code point; case matters, and a prefix orders before a longer String |
| Bytes | octet by octet, each an unsigned number; a prefix orders before longer Bytes |
| Array | element by element (see Array ordering, below) |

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

An Int and a Float compare exactly, with no rounding.
This holds near zero, at the ends of the Int range, and for large numbers where a Float cannot hold every Int:

```frost
[
    9007199254740993 > 9007199254740992.0,
    9007199254740992 <= 9007199254740992.0,
    9223372036854775807 < 9223372036854775808.0,
    0 < 5e-324,
]
#= {result: [true, true, true, true]}
```

[`global@sorted`] sorts an Array by this order.

Null, Bool, Map, Function, and Opaque have no order.
Ordering two values of one of these types raises an error:

```frost
true < false
#= {raises: 'not orderable'}
```

Values of two different types can be ordered only if both are numbers.
Any other mix raises an error, such as an Int and a String, a String and Bytes, or an Array and a number:

```frost
1 < '1'
#= {raises: 'Int and String'}
```

### Equality and ordering across Int and Float

Ordering compares numbers by value, but equality also compares their types.
So an Int and a Float of the same value order as equal, but are not equal.
`1 <= 1.0` and `1 >= 1.0` are both `true`, while `1 == 1.0` is `false`:

```frost
[1 <= 1.0, 1 >= 1.0, 1 < 1.0, 1 == 1.0]
#= {result: [true, true, false, false]}
```

`-0.0` and `0.0` behave the same way; see [`lang.types.numbers`].

### Array ordering

Two Arrays compare element by element, from the start.
The first pair of elements that do not order as equal decides the result.
Two elements order as equal if they are equal by `==`, are numbers of the same value, or are Arrays that order as equal.
If one Array runs out while every pair so far orders as equal, the shorter Array orders first.
If both run out together, they order as equal.

```frost
[
    [2] > [1, 100],
    [] < [0],
    [1, 'x'] < [1.0, 'y'],
    [[1, 2], 3] < [[1, 3], 0],
    [[1], 'x'] < [[1.0], 'y'],
    [1, 2] <= [1, 2.0],
]
#= {result: [true, true, true, true, true, true]}
```

Only the deciding pair needs an order.
Pairs before it are skipped when they are equal, even if their type has no order, such as two `null`s:

```frost
[[null, 1] < [null, 2], [{a: 1}] <= [{a: 1}]]
#= {result: [true, true]}
```

Elements after the deciding pair are never compared:

```frost
[1, null] < [2, 'x']
#= {result: true}
```

If the deciding pair has no order, comparing the Arrays raises an error:

```frost
[1, 2] < [1, 'foo']
#= {raises: 'Int and String'}
```

## Combining comparisons

A comparison takes two operands.
To test several comparisons at once, join them with `and`:

```frost
def x = 2
1 < x and x < 3
#= {result: true}
```

Comparisons do not chain: a comparison cannot be an operand of another comparison unless it is in parentheses.
This holds for orderings and equalities alike, so `a < b < c`, `a == b == c`, and `a < b == c` are all rejected.
A range test written as in mathematics is a common mistake:

```rejected-frost
def x = 2
1 < x < 3
```

Write `1 < x and x < 3` instead.

To compare the Bool result of a comparison, put the comparison in parentheses:

```frost
(1 < 2) == true
#= {result: true}
```

A parenthesized comparison gives a Bool, so ordering it against a number raises an error:

```frost
(1 < 2) < 3
#= {raises: 'Bool and Int'}
```

## Logical operators

`and`, `or`, and `not` work on truthiness.
Only `null` and `false` are falsy; every other value is truthy, including `0`, `''`, and `[]` (see [`lang.expressions`]).

### The `and` and `or` operators

`a and b` gives `a` if `a` is falsy, and `b` otherwise.
`a or b` gives `a` if `a` is truthy, and `b` otherwise.
The result is one of the operands itself, not a Bool:

```frost
[null or 'default', false or 0, 42 and 'yes', 0 and 1, false or null]
#= {result: ['default', 0, 'yes', 1, null]}
```

Both operators short-circuit.
The left operand is always evaluated.
The right operand is evaluated only when the left one does not decide the result.
So an error in a right operand that is not evaluated is never raised:

```frost
[null and 1 / 0, 1 or 1 / 0]
#= {result: [null, 1]}
```

When the right operand is evaluated, its error is raised:

```frost
true and 1 / 0
#= {raises: 'by zero'}
```

A right operand that is not evaluated is still compiled, so every name in it must be defined (see [`lang.bindings`]).

A chain stops at the first operand that decides it: an `and` chain at its first falsy operand, an `or` chain at its first truthy one.
If no operand decides it, the chain gives its last operand:

```frost
[1 and null and 3, 1 and 2 and 3, null or false or 7, null or false]
#= {result: [null, 3, 7, false]}
```

How a chain of one operator is grouped does not change its result: `(a and b) and c` and `a and (b and c)` give the same value, and so do `(a or b) or c` and `a or (b or c)`.

`and` binds tighter than `or`, and both bind looser than comparison.
So a condition can join comparisons without parentheses.
In the example below, the second and third conditions differ only in their parentheses:

```frost
def n = 5

[
    n > 0 and n < 10,
    n > 3 or n < 0 and n == 0,
    (n > 3 or n < 0) and n == 0,
]
#= {result: [true, true, false]}
```

`x or default` gives a default for a value that may be `null`.
It gives the default when `x` is `false`, too.

`c and a or b` works like a conditional: it gives `a` if `c` is truthy, and `b` otherwise.
This works only when `a` is truthy, because a falsy `a` falls through to `b`.
An `if` expression does not have this problem (see [`lang.expressions`]).
Here, `c and false or 'no'` gives `'no'`, but the `if` expression gives `false`:

```frost
def c = true

[
    c and 'yes' or 'no',
    c and false or 'no',
    if c: false else: 'no',
]
#= {result: ['yes', 'no', false]}
```

### The `not` operator

`not x` gives `true` if `x` is falsy, and `false` if it is truthy.
It takes a value of any type, and always gives a Bool:

```frost
[not null, not false, not 0, not '', not [], not not 'x']
#= {result: [true, true, false, false, false, true]}
```

[`global@inv`] makes a function that gives `not` of another function's result, as in `xs @ filter(inv(is_null))`.

`not` cannot negate a pattern or a type constraint ([`lang.patterns`] shows how to exclude a type).

## Operators as functions

An operator is not a function.
Each binary operator except `and` and `or` has a global function that gives the same result, for use where a function is needed:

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
[[1, 2, 3] @ reduce(plus), 2 @ times(3), less_than_or_equal(1, 1.0)]
#= {result: [6, 6, true]}
```

An operator written alone, as in `(+)`, is rejected; use its global.
An operator with only one operand, as in `(+ 1)` or `xs @ map(* 2)`, is rejected too.
Write an abbreviated lambda instead (see [`lang.functions`]):

```frost
def xs = [1, 2, 3]
xs @ map($($ * 2))
#= {result: [2, 4, 6]}
```

## Operators Frost does not have

Several operators common in other languages are not part of Frost.
This section names what to write instead.

There is no power operator, such as `**` or `^`.
[`std.math.pow`] computes a power:

```frost
def math = import('std.math')
math.pow(2, 10)
#= {result: 1024}
```

There is no floor division operator `//`.
`/` on two Ints already gives an Int, rounded toward zero.

There are no bitwise operators, such as `&`, `|`, `^`, `~`, `<<`, and `>>`.
The `std.bits` module has functions for them: [`std.bits.band`], [`std.bits.bor`], [`std.bits.bxor`], and [`std.bits.bnot`], and the shifts [`std.bits.shift_left`], [`std.bits.shift_right_arithmetic`], and [`std.bits.shift_right_logical`].

A binding is never reassigned, so there is no increment or compound assignment, such as `x++`, `x--`, or `x += 1`.
Bind the new value to a new name with `def` (see [`lang.bindings`]).

Two minus signs with no space between them, as in `--x` or `a--b`, are two separate `-` operators: `--x` is `-(-x)`, and `a--b` is `a - (-b)`.
They draw a warning (see [`lang.errors`]); put a space between them, as in `- -x` or `a - -b`.

Equality is written `==`, and inequality `!=`; there is no `===`, `!==`, `<>`, or `~=`.
Less than or equal is written `<=`; `=<` is rejected.
[`lang.lexical`] covers typographic signs, such as the single-character less-than-or-equal sign, and operators written with a space inside, such as `< =`.

The logical operators are the words `and`, `or`, and `not`; there is no `&&`, `||`, or `!`.
There is no `??` or `?:` either: `a or b` already gives `b` when `a` is `null` or `false`.

There is no infix `not`, such as `a not in b` or `a is not b`.
Put `not` before the whole expression, as in `not xs @ contains(x)`.

There is no `in` operator.
[`global@contains`] tests membership in an Array, String, or Bytes, and [`global@has`] tests whether a Map has a key.

`|` separates the alternatives of a pattern (see [`lang.patterns`]); it is not an operator in an expression.

There is no `++` or `..` operator for joining; use `+`.

There is no range operator, such as `a..b`.
[`global@range`] makes an Array of Ints from the start up to, but not including, the end:

```frost
range(1, 4)
#= {result: [1, 2, 3]}
```
