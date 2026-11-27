# Types

Every Frost value has one of ten types.
This page lists the types and the type categories that group them,
shows how a script tests a value's type and converts a value to another type,
and states what follows from values never changing.
The sub-pages [`lang.types.numbers`], [`lang.types.text`], and [`lang.types.collections`]
cover the literals and rules of those types in full.

## The ten types

The ten types are:

| Type | Its values | Written as | Details |
|---|---|---|---|
| Null | `null` alone | `null` | this page |
| Bool | `true` and `false` | `true`, `false` | this page |
| Int | 64-bit signed integers | `42`, `0xff` | [`lang.types.numbers`] |
| Float | finite 64-bit floating-point numbers | `1.5`, `1e3` | [`lang.types.numbers`] |
| String | Unicode text | `'hi'` | [`lang.types.text`] |
| Bytes | sequences of octets | `x'6869'` | [`lang.types.text`] |
| Array | sequences of elements | `[1, 'a']` | [`lang.types.collections`] |
| Map | entries, each a key and a value | `{a: 1}` | [`lang.types.collections`] |
| Function | functions, to be called | `fn x -> x + 1` | this page, [`lang.functions`] |
| Opaque | values a host or native module makes | no literal | this page |

[`global@type`] gives the name of a value's type, as a String:

```frost
[type(null), type(true), type(42), type(1.5), type('hi'), type(x'6869')]
#= {result: ['Null', 'Bool', 'Int', 'Float', 'String', 'Bytes']}
```

```frost
[type([1, 'a']), type({a: 1}), type(fn x -> x + 1)]
#= {result: ['Array', 'Map', 'Function']}
```

No value belongs to two types.
A Float whose value is whole is still a Float, not an Int.
Bytes are not a String, even when they hold that String's UTF-8 encoding:

```frost
[type(2.0), type(2), type(x'6869'), type('hi')]
#= {result: ['Float', 'Int', 'Bytes', 'String']}
```

[`lang.operators`] covers what this means for equality and ordering.

## Null and Bool

`null` is the one value of type Null.
It stands for the absence of a value.
It equals only itself:

```frost
[null, type(null), null == null, null == false, null == 0]
#= {result: [null, 'Null', true, false, false]}
```

`true` and `false` are the two values of type Bool.
Each equals only itself:

```frost
[true, false, type(false), true == false, false == false, true == 1, false == null]
#= {result: [true, false, 'Bool', false, true, false, false]}
```

`null`, `true`, and `false` are literals: keywords that are values wherever an expression stands (see [`lang.lexical`]).
How `null` and `false` behave as conditions is on [`lang.expressions`], under truthiness.

## Functions

A Function is a value that a script calls.
Every kind of function has type Function:
a lambda, a named lambda, an abbreviated lambda, a function defined by `defn`,
a global, and a function that a module provides or that another function returns.

```frost
defn named(x) -> x
[
    type(fn x -> x),
    type(fn f(x) -> x),
    type(named),
    type($($ + 1)),
    type(len),
    type(import('std.math').sqrt),
    type(curry(plus, 1)),
]
#= {result: ['Function', 'Function', 'Function', 'Function', 'Function', 'Function', 'Function']}
```

[`lang.functions`] covers making, calling, and passing functions.
When two Functions are equal is on [`lang.operators`].

## Opaque values

An Opaque is a value that a host or a native module makes, carrying data of its own.
A script can bind an Opaque, pass it to functions, return it, and store it as an element or a Map value,
but cannot look inside it.
There is no Opaque literal: no Frost code makes an Opaque itself.

For example, [`std.math.special_float`] gives an Opaque for a name such as `'inf'`:

```frost
def math = import('std.math')
def inf = math.special_float('inf')
def held = {value: inf, list: [inf, inf]}
def give = fn -> inf
[type(inf), is_opaque(inf), type(held.value), len(held.list), type(give())]
#= {result: ['Opaque', true, 'Opaque', 2, 'Opaque']}
```

An Opaque has no elements or entries.
It is not a Function.
Indexing it, a field access on it, or calling it raises an error:

```frost
def inf = import('std.math').special_float('inf')
inf.sign
#= {raises: 'Cannot index value of type Opaque'}
```

```frost
def inf = import('std.math').special_float('inf')
inf(1)
#= {raises: 'Attempt to call non-function value of type Opaque'}
```

Arithmetic, concatenation, negation, and ordering raise an error for an Opaque operand:

```frost
def inf = import('std.math').special_float('inf')
inf + 1
#= {raises: 'Cannot add incompatible types: Opaque + Int'}
```

```frost
def inf = import('std.math').special_float('inf')
inf < inf
#= {raises: 'Type Opaque is not orderable'}
```

```frost
def inf = import('std.math').special_float('inf')
-inf
#= {raises: 'Cannot negate value of type Opaque'}
```

An Opaque is never a Map key.
Building or reading a Map with one as a key raises an error:

```frost
def inf = import('std.math').special_float('inf')
{[inf]: 1}
#= {raises: 'Type Opaque is not a valid Map key'}
```

```frost
def inf = import('std.math').special_float('inf')
{a: 1}[inf]
#= {raises: 'Type Opaque is not a valid Map key'}
```

A function that takes only certain types raises an error when given an Opaque, as for any argument of the wrong type:

```frost
def math = import('std.math')
math.sqrt(math.special_float('inf'))
#= {raises: 'requires Numeric as argument 1, got Opaque'}
```

Only a function made to take an Opaque, such as one from the module or host that made it, works with what it holds.
Equality works on an Opaque; when two Opaques are equal is on [`lang.operators`].
`and`, `or`, and `not` work on an Opaque too, and go by truthiness (see [`lang.expressions`]).

## Type categories

A type category names a set of types.
The categories overlap: an Int is Primitive, Numeric, and Nonnull.

| Category | Types | Predicate |
|---|---|---|
| Primitive | Null, Bool, Int, Float, String, Bytes | [`global@is_primitive`] |
| Numeric | Int, Float | [`global@is_numeric`] |
| Structured | Array, Map | [`global@is_structured`] |
| Flat | String, Bytes | [`global@is_flat`] |
| Nonnull | every type but Null | [`global@is_nonnull`] |

Function and Opaque belong to no category but Nonnull.
Nonnull holds `false`, though `false` is [falsy](frost:lang.expressions).

A category's predicate gives `true` for a value of one of its types:

```frost
[is_primitive(x''), is_numeric(1.5), is_structured({}), is_flat('a'), is_nonnull(false)]
#= {result: [true, true, true, true, true]}
```

It gives `false` for any other value:

```frost
[is_primitive(len), is_primitive([]), is_numeric(true), is_flat([]), is_nonnull(null)]
#= {result: [false, false, false, false, false]}
```

Error messages use the category names too, as in "requires Numeric as argument 1".
The type and category names are also the type constraints of a pattern, written after `is`; see [`lang.patterns`].

## Testing a value's type

A predicate tests whether a value has a type or belongs to a category.
It gives a Bool.
There is one predicate per type, below, and one per category, in the table under "Type categories":

| Type | Predicate |
|---|---|
| Null | [`global@is_null`] |
| Bool | [`global@is_bool`] |
| Int | [`global@is_int`] |
| Float | [`global@is_float`] |
| String | [`global@is_string`] |
| Bytes | [`global@is_bytes`] |
| Array | [`global@is_array`] |
| Map | [`global@is_map`] |
| Function | [`global@is_function`] |
| Opaque | [`global@is_opaque`] |

```frost
[is_int(1), is_int(1.0), is_float(1.0), is_string(x'61'), is_bytes(x'61'), is_function(len)]
#= {result: [true, false, true, false, true, true]}
```

A predicate tests only the value it is given, never what that value contains.
An Array of Nulls is an Array, not Null:

```frost
[is_null([null]), is_function([len]), is_flat(['a']), is_array([null])]
#= {result: [false, false, false, true]}
```

A type name is not a value.
In an expression it is an ordinary name (see [`lang.lexical`]),
so comparing with one is a compile error, "`Int` is not defined":

```rejected-frost
type(1) == Int
```

A script compares the result of `type` with a String, or calls a predicate:

```frost
[type(1) == 'Int', is_int(1)]
#= {result: [true, true]}
```

`is` tests a type only in a pattern (see [`lang.patterns`]).

## Rendering and converting values

Every value has a String form, which [`global@to_string`] gives.
A format String's interpolation and [`global@print`] render values the same way
(see [`lang.types.text`] and [`lang.errors`]):

```frost
def xs = [1, 'a', null]
print(xs)
[to_string(42), to_string(null), to_string(xs) == $'${xs}']
#= {result: ['42', 'null', true], printed: ['[ 1, "a", null ]']}
```

A String renders as its text, and quoted inside a structure.
A Function and an Opaque render in angle brackets:

```frost
def inf = import('std.math').special_float('inf')
[to_string('hi'), to_string(['hi', 2.0]), to_string(len), to_string(inf)]
#= {result: ['hi', '[ "hi", 2.0 ]', '<Function>', '<SpecialFloat: inf>']}
```

The other conversions are globals too, each taking the types it can convert from:

| Global | Converts | From |
|---|---|---|
| [`global@to_int`] | to an Int | Int, Float, String |
| [`global@to_float`] | to a Float | Int, Float, String |
| [`global@to_bytes`] | to Bytes | String, Bytes |
| [`global@from_utf8`] | UTF-8 Bytes to a String | Bytes |

Each of these conversions follows one rule, in two parts.
A value of the right type whose content does not convert gives `null`:

```frost
[to_int('42'), to_int('4x'), to_float('1.5'), to_bytes('hi'), from_utf8(x'6869'), from_utf8(x'ff')]
#= {result: [42, null, 1.5, x'6869', 'hi', null]}
```

A value of a type the conversion does not convert from raises an error:

```frost
to_int([4, 2])
#= {raises: 'Function to_int requires Int or Float or String as argument 1, got Array'}
```

[`global@to_entries`] gives a Map's entries as an Array of `{key, value}` Maps,
and [`global@from_entries`] builds a Map from such an Array:

```frost
def entries = to_entries({b: 2, a: 1})
[entries, from_entries(entries)]
#= {result: [[{key: 'a', value: 1}, {key: 'b', value: 2}], {a: 1, b: 2}]}
```

`from_entries` is outside the rule above: an element it cannot convert raises an error, rather than giving `null`:

```frost
from_entries([{key: 'a'}])
#= {raises: 'requires a value in every element'}
```

No global converts to a Bool.
Truthiness gives one for any value (see [`lang.expressions`]), as `not not x` does:

```frost
[not not 0, not not '', not not null, not not false]
#= {result: [true, true, false, false]}
```

Each global's entry gives its exact rules.

## Value semantics

Values never change (see [`lang.overview`]).
This section states what follows from that rule for a script.

### Names, arguments, and captures

A value under two names is one value that neither name can change.
Deriving through one name leaves the value under both names as it was:

```frost
def a = [1, 2]
def b = a
def c = b + [3]
[a, b, c]
#= {result: [[1, 2], [1, 2], [1, 2, 3]]}
```

Two values derived from one base are independent of each other:

```frost
def base = [1]
def two = base + [2]
def three = base + [3]
[base, two, three]
#= {result: [[1], [1, 2], [1, 3]]}
```

A function never changes its argument.
Whatever the callee derives from its parameter, the caller's value stays as it was:

```frost
defn push(xs, x) -> xs + [x]
def base = [1]
def grown = push(base, 2)
[grown, base]
#= {result: [[1, 2], [1]]}
```

A value a lambda captures (see [`lang.functions`]) never changes, however often the lambda derives from it.
A later derivation from the same binding does not reach it either:

```frost
def base = [1]
def push = fn x -> base + [x]
def peek = fn -> base
def later = base + [9]
[push(2), peek(), push(3), peek(), later]
#= {result: [[1, 2], [1], [1, 3], [1], [1, 9]]}
```

No operation changes its inputs.
The operands of an operator, and the collection given to [`global@map`], [`global@filter`], [`global@reduce`], or [`global@each`],
stay as they were:

```frost
def xs = [1, 2]
def doubled = map(xs, fn x -> x * 2)
def m = {k: 1}
def merged = m + {k: 2}
[xs, doubled, m, merged]
#= {result: [[1, 2], [2, 4], {k: 1}, {k: 2}]}
```

A structure that holds one value in two places holds two independent elements as far as a script can tell:

```frost
def inner = [1]
def outer = [inner, inner]
def grown = outer[0] + [2]
[outer, grown, inner]
#= {result: [[[1], [1]], [1, 2], [1]]}
```

### Literals

Two identical literals are two independent values.
Deriving from one leaves the other as it was:

```frost
def a = [1]
def b = [1]
def c = a + [2]
[a, b, c]
#= {result: [[1], [1], [1, 2]]}
```

Each call evaluates the literals in a function body anew.
Deriving from it in one call never changes what the next call starts from:

```frost
defn fresh(x) -> {
    def base = [0]
    base + [x]
}
[fresh(1), fresh(2), fresh(1)]
#= {result: [[0, 1], [0, 2], [0, 1]]}
```

### Failed operations

An operation that raises an error leaves its operands as they were.
Here, [`global@try_call`] calls a function and catches any error it raises:

```frost
def xs = [1]
def r = try_call(fn -> xs + 5)
[r.ok, xs]
#= {result: [false, [1]]}
```

A function that derives from its argument and then raises an error leaves the caller's value as it was,
so a second attempt starts from the original:

```frost
defn attempt(xs, fail) -> {
    def grown = xs + [2]
    if fail: error('failed') else: grown + ['done']
}
def base = [1]
def first = try_call(attempt, [base, true])
[first.ok, base, attempt(base, false)]
#= {result: [false, [1], [1, 2, 'done']]}
```

Raising and catching errors is on [`lang.errors`].

### Equality of derived values

Values with equal contents are equal, however each was built:

```frost
def a = [1] + [2] + [3]
def b = [1, 2] + [3]
def c = reduce([2, 3], [1], fn acc, x -> acc + [x])
[a == b, b == c, a == [1, 2, 3]]
#= {result: [true, true, true]}
```

Functions and Opaques have their own equality rules; see [`lang.operators`].

A script cannot tell whether two names hold one value or two equal values.
It never needs to copy a value to protect it from change.

### Updating a structure

There is no syntax that changes a value in place.
Assigning to an element or an entry is rejected,
with help that begins "Frost values are immutable; bind an updated value to a new name":

```rejected-frost
def xs = [1, 2, 3]
xs[0] = 10
```

```rejected-frost
def m = {k: 1}
m.k = 2
```

A script instead binds the updated value to a new name.
`+` extends an Array or merges into a Map (see [`lang.operators`]),
and [`global@dig_set`] replaces a value at a path of indexes and keys:

```frost
def xs = [1, 2, 3]
def m = {k: 1, list: [1, 2]}
[xs + [4], dig_set(xs, 20, 1), m + {k: 2}, dig_set(m, 9, 'list', 0)]
#= {result: [[1, 2, 3, 4], [1, 20, 3], {k: 2, list: [1, 2]}, {k: 1, list: [9, 2]}]}
```

A name is never rebound either; see [`lang.bindings`].
