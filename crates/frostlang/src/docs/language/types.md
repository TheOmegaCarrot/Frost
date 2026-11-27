# Types

Every Frost value has exactly one of ten types.
This page covers the types and the type categories that group them.
It shows how to test a value's type and how to convert a value to another type.
It also shows what immutability means in practice.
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
| Opaque | values made by the host or a native module | no literal | this page |

[`global@type`] returns the name of a value's type, as a String:

```frost
[type(null), type(true), type(42), type(1.5), type('hi'), type(x'6869')]
#= {result: ['Null', 'Bool', 'Int', 'Float', 'String', 'Bytes']}
```

```frost
[type([1, 'a']), type({a: 1}), type(fn x -> x + 1)]
#= {result: ['Array', 'Map', 'Function']}
```

No value belongs to two types.
A Float with a whole-number value is still a Float, not an Int.
A Bytes value is not a String, even when it holds that String's UTF-8 encoding:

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

`null`, `true`, and `false` are keywords (see [`lang.lexical`]).
`null` and `false` are the only falsy values; every other value is truthy (see [`lang.expressions`]).

## Functions

A Function is a value that can be called.
Every kind of function (see [`lang.functions`]) has type Function:
a lambda, a named lambda, an abbreviated lambda, a function defined by `defn`,
a global function such as `len`, and a function that a module provides or that another function returns.

```frost
defn named(x) -> x

defn adder(n) -> fn x -> x + n

[
    type(fn x -> x),
    type(fn f(x) -> x),
    type(named),
    type($($ + 1)),
    type(len),
    type(import('std.math').sqrt),
    type(adder(1)),
]
#= {result: ['Function', 'Function', 'Function', 'Function', 'Function', 'Function', 'Function']}
```

Here, `import('std.math')` returns a module of the standard library (see [`lang.modules`]).
[`lang.operators`] covers when two Functions are equal.

## Opaque values

An Opaque is a value made by the [host](frost:lang.overview), the application running the script,
or by a native module, a module written outside Frost such as `std.math`.
It carries data of its own, which a script cannot look inside.
A script can bind an Opaque, pass it to functions, return it,
and store it in an Array or as a Map value.
To use the data it holds, a script passes it to a function made for it,
such as one from the module or host that made it.
There is no Opaque literal: a script gets an Opaque only from a function that makes one.

For example, a Float is always finite, so `std.math` represents infinity and NaN as Opaques.
[`std.math.special_float`] returns one for a name such as `'inf'`.
This example gets one, stores it in a Map and an Array, and returns it from a function:

```frost
def math = import('std.math')
def inf = math.special_float('inf')

def held = {value: inf, list: [inf, inf]}
def give = fn -> inf

[type(inf), is_opaque(inf), type(held.value), len(held.list), type(give())]
#= {result: ['Opaque', true, 'Opaque', 2, 'Opaque']}
```

Equality works on an Opaque; [`lang.operators`] covers when two Opaques are equal.
An Opaque is truthy, so `and`, `or`, `not`, and `if` work on it as on any other truthy value.

An Opaque has no elements or entries, and it is not a Function.
Indexing it, accessing a field on it, or calling it raises an error.
Arithmetic, concatenation, negation, and ordering raise an error when an operand is an Opaque.
An Opaque is never a Map key:
building a Map with one as a key, or looking one up as a key, raises an error.
A function that does not accept an Opaque, such as [`std.math.sqrt`], raises an error when given one.
For example, adding to an Opaque raises an error:

```frost
def inf = import('std.math').special_float('inf')
inf + 1
#= {raises: 'incompatible'}
```

## Testing a value's type

A predicate is a global that tests whether a value has a type, and returns a Bool.
There is one for each type:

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
[
    is_int(1),
    is_int(1.0),
    is_float(1.0),
    is_string(x'61'),
    is_bytes(x'61'),
    is_function(len),
]
#= {result: [true, false, true, false, true, true]}
```

Each type category also has a predicate; see "Type categories" below.

A predicate tests only the value it is given, not what that value contains.
An Array is an Array, whatever its elements are:

```frost
[is_null([null]), is_function([len]), is_string(['a']), is_array([null])]
#= {result: [false, false, false, true]}
```

A script can also compare the result of `type` with a type's name, as a String:

```frost
[type(1) == 'Int', is_int(1)]
#= {result: [true, true]}
```

A type name is not a value.
In an expression, `Int` is an ordinary name (see [`lang.lexical`]).
No global has that name, so comparing with a bare type name is rejected:

```rejected-frost
type(1) == Int
```

Write `type(1) == 'Int'` or `is_int(1)` instead.

`is` tests a type only inside a pattern (see [`lang.patterns`]).
Writing `x is Int` as an expression is rejected; write `is_int(x)` instead.

## Type categories

A type category names a set of types.
The categories overlap: an Int is Primitive, Numeric, and Nonnull.

| Category | Types | Predicate |
|---|---|---|
| Primitive | Null, Bool, Int, Float, String, Bytes | [`global@is_primitive`] |
| Numeric | Int, Float | [`global@is_numeric`] |
| Structured | Array, Map | [`global@is_structured`] |
| Flat | String, Bytes | [`global@is_flat`] |
| Nonnull | every type except Null | [`global@is_nonnull`] |

A Function or an Opaque is in no category except Nonnull.
`false` is Nonnull, even though `false` is falsy.

A category's predicate returns `true` for a value of one of its types:

```frost
[
    is_primitive(x''),
    is_numeric(1.5),
    is_structured({}),
    is_flat('a'),
    is_nonnull(false),
]
#= {result: [true, true, true, true, true]}
```

It returns `false` for any other value:

```frost
[
    is_primitive(len),
    is_primitive([]),
    is_numeric(true),
    is_flat([]),
    is_nonnull(null),
]
#= {result: [false, false, false, false, false]}
```

The type and category names are also the type constraints of a pattern, written after `is`; see [`lang.patterns`].

## Rendering and converting values

Every value has a String form, which [`global@to_string`] returns.
A format String's interpolation and [`global@print`] render values the same way
(see [`lang.types.text`] for format Strings and [`lang.errors`] for printing):

```frost
def xs = [1, 'a', null]
print(xs)

[to_string(42), to_string(null), to_string(xs) == $'${xs}']
#= {result: ['42', 'null', true], printed: ['[ 1, "a", null ]']}
```

A String on its own renders as its text.
Inside an Array or a Map, it renders in double quotes.
A Function and an Opaque render in angle brackets:

```frost
def inf = import('std.math').special_float('inf')

[
    to_string('hi'),
    to_string(['hi', 2.0]),
    to_string(len),
    to_string(inf),
]
#= {result: ['hi', '[ "hi", 2.0 ]', '<Function>', '<SpecialFloat: inf>']}
```

Other globals convert a value to another type.
Each accepts only certain types:

| Function | Result | Accepts |
|---|---|---|
| [`global@to_int`] | Int | Int, Float, String |
| [`global@to_float`] | Float | Int, Float, String |
| [`global@to_bytes`] | Bytes | String, Bytes |
| [`global@from_utf8`] | String, decoded from UTF-8 | Bytes |

Each function's entry gives its full rules.

These four functions follow the same rule.
If the value has an accepted type but its content cannot be converted, the result is `null`:

```frost
[
    to_int('42'),
    to_int('4x'),
    to_float('1.5'),
    to_bytes('hi'),
    from_utf8(x'6869'),
    from_utf8(x'ff'),
]
#= {result: [42, null, 1.5, x'6869', 'hi', null]}
```

If the value has a type the function does not accept, it raises an error:

```frost
to_int([4, 2])
#= {raises: 'got Array'}
```

[`global@to_entries`] returns a Map's entries as an Array of `{key, value}` Maps,
and [`global@from_entries`] builds a Map from such an Array:

```frost
def entries = to_entries({b: 2, a: 1})

[entries, from_entries(entries)]
#= {result: [[{key: 'a', value: 1}, {key: 'b', value: 2}], {a: 1, b: 2}]}
```

`from_entries` raises an error if an element is not a Map with a `key` and a `value`,
or if an element's key cannot be a Map key:

```frost
from_entries([{key: 'a'}])
#= {raises: 'every element'}
```

No global converts a value to a Bool.
To get a value's truthiness as a Bool, write `not not x`:

```frost
[not not 0, not not '', not not null, not not false]
#= {result: [true, true, false, false]}
```

## Value semantics

Values never change (see [`lang.overview`]).
In a language where values can change, a value shared in two places
can be changed in one place, and the other place then sees the change.
In Frost that never happens.
This section shows the common cases.

### Names, arguments, and captures

When two names hold the same value, neither name can change it.
Values built from it leave it unchanged, and are independent of each other:

```frost
def a = [1, 2]
def b = a
def c = b + [3]
def d = b + [4]

[a, b, c, d]
#= {result: [[1, 2], [1, 2], [1, 2, 3], [1, 2, 4]]}
```

A function never changes its arguments.
Whatever a function builds from a parameter, the caller's value stays the same:

```frost
defn push(xs, x) -> xs + [x]

def base = [1]
def grown = push(base, 2)

[grown, base]
#= {result: [[1, 2], [1]]}
```

A value that a lambda captures (see [`lang.functions`]) never changes,
however often the lambda builds new values from it.
Building a new value from `base` after the lambda is made does not change what the lambda sees either:

```frost
def base = [1]
def push = fn x -> base + [x]
def peek = fn -> base

def later = base + [9]

[push(2), peek(), push(3), peek(), later]
#= {result: [[1, 2], [1], [1, 3], [1], [1, 9]]}
```

No operation changes its inputs.
The operands of an operator stay the same.
So does the collection given to [`global@map`], [`global@filter`], [`global@reduce`], or [`global@each`]:

```frost
def xs = [1, 2]
def doubled = xs @ map($($ * 2))

def m = {k: 1}
def merged = m + {k: 2}

[xs, doubled, m, merged]
#= {result: [[1, 2], [2, 4], {k: 1}, {k: 2}]}
```

When a structure holds the same value in two places, the two elements are independent.
Building from one leaves the other unchanged:

```frost
def inner = [1]
def outer = [inner, inner]
def grown = outer[0] + [2]

[outer, grown, inner]
#= {result: [[[1], [1]], [1, 2], [1]]}
```

### Literals

A literal is never shared state.
Two identical literals make two independent values:

```frost
def a = [1]
def b = [1]
def c = a + [2]

[a, b, c]
#= {result: [[1], [1], [1, 2]]}
```

A literal in a function body makes a new value on each call.
What one call builds from it never changes what the next call starts with:

```frost
defn fresh(x) -> {
    def base = [0]
    base + [x]
}

[fresh(1), fresh(2), fresh(1)]
#= {result: [[0, 1], [0, 2], [0, 1]]}
```

### Failed operations

An operation that raises an error leaves its operands unchanged.
Here, [`global@try_call`] calls a function and catches any error it raises.
It returns a Map whose `ok` entry is `false` when the function raised an error:

```frost
def xs = [1]
def r = try_call(fn -> xs + 5)

[r.ok, xs]
#= {result: [false, [1]]}
```

A function may build from its argument and then raise an error.
The caller's value is still unchanged, so a second attempt starts from the original.
Given an Array as its second argument, `try_call` passes its elements to the function as arguments:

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

Raising and catching errors is covered on [`lang.errors`].

### Equal contents

Values with equal contents are equal, no matter how each was built:

```frost
def a = [1] + [2] + [3]
def b = [1, 2] + [3]
def c = [2, 3] @ reduce([1], fn (acc, x) -> acc + [x])

[a == b, b == c, a == [1, 2, 3]]
#= {result: [true, true, true]}
```

Functions and Opaques have their own equality rules; see [`lang.operators`].

A script cannot tell whether two names hold one value or two equal values.
It never needs to copy a value to protect it from change.

### Updating a structure

To update a structure, build an updated value and bind it to a new name.
`+` extends an Array or merges into a Map (see [`lang.operators`]).
[`global@dig_set`] takes a structure, the new value, and then the path of indexes and keys at which to put it:

```frost
def xs = [1, 2, 3]
def m = {k: 1, list: [1, 2]}

[
    xs + [4],
    dig_set(xs, 20, 1),
    m + {k: 2},
    dig_set(m, 9, 'list', 0),
]
#= {result: [[1, 2, 3, 4], [1, 20, 3], {k: 2, list: [1, 2]}, {k: 1, list: [9, 2]}]}
```

There is no syntax that changes a value in place.
Assigning to an element or an entry, as in many other languages, is rejected:

```rejected-frost
def xs = [1, 2, 3]
xs[0] = 10
```

```rejected-frost
def m = {k: 1}
m.k = 2
```

A name is never rebound either; see [`lang.bindings`].
