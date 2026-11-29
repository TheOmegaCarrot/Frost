# Types

Every Frost value has exactly one of ten types.
This page covers the types, the type categories that group them,
how to test a value's type and convert a value to another type, and what immutability means in practice.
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
| Function | values that can be called | `fn x -> x + 1` | this page, [`lang.functions`] |
| Opaque | values made by the host or a native module | no literal | this page |

[`global@type`] returns the name of a value's type, as a String.
A Float with a whole-number value is still a Float, not an Int.
A Bytes value is not a String, even when it holds that String's UTF-8 encoding:

```frost
[type(null), type(2), type(2.0), type('hi'), type(x'6869'), type([1, 'a']), type({a: 1})]
#= {result: ['Null', 'Int', 'Float', 'String', 'Bytes', 'Array', 'Map']}
```

So `2 == 2.0` and `x'6869' == 'hi'` are both `false`; [`lang.operators`] gives the rules for equality and ordering.

## Null and Bool

`null` is the one value of type Null.
It stands for the absence of a value.
`true` and `false` are the two values of type Bool.
`null` and `false` are the only falsy values; every other value is truthy (see [`lang.expressions`]).

## Functions

A Function is a value that can be called.
Every kind of function has type Function, including a global function such as `len`
and a function that a module provides (see [`lang.functions`]):

```frost
[type(fn x -> x), type($($ + 1)), type(len), type(import('std.math').sqrt)]
#= {result: ['Function', 'Function', 'Function', 'Function']}
```

## Opaque values

An Opaque is a value made by the [host](frost:lang.overview) (the application running the script)
or by a native module.
A native module is one written outside Frost, such as `std.math`.
An Opaque carries data of its own, which a script cannot look inside.
To use that data, a script passes the Opaque to a function made for it,
such as one from the module or host that made it.

For example, a Float is always finite, so `std.math` represents infinity and NaN as Opaques.
[`std.math.special_float`] returns one for a name such as `'inf'`:

```frost
def inf = import('std.math').special_float('inf')

[type(inf), is_opaque(inf), inf == inf]
#= {result: ['Opaque', true, true]}
```

[`lang.operators`] covers when two Opaques are equal.
A script can store an Opaque, pass it to functions, render it, compare it with `==` and `!=`, and test its truthiness.
Any other operation on an Opaque raises an error:

```frost
def inf = import('std.math').special_float('inf')
inf + 1
#= {raises: 'incompatible'}
```

## Testing a value's type

Each type has a predicate, a global that returns whether a value has that type:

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

Each type category also has a predicate; see "Type categories" below.

A script can also compare the result of `type` with a type's name, as a String:

```frost
[type(1) == 'Int', is_int(1)]
#= {result: [true, true]}
```

A bare type name is not a value.
In an expression, `Int` is an ordinary name (see [`lang.lexical`]) with nothing bound to it,
so comparing with it is rejected:

```rejected-frost
type(1) == Int
```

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

Null is Primitive, a Bool is not Numeric, and `false` is Nonnull even though it is falsy:

```frost
[is_primitive(null), is_numeric(true), is_nonnull(false)]
#= {result: [true, false, true]}
```

The type and category names are also the type constraints of a pattern, written after `is`; see [`lang.patterns`].

## Rendering and converting values

Every value has a String form, which [`global@to_string`] returns.
A format String's interpolation and [`global@print`] render values the same way
(see [`lang.types.text`] for format Strings).
A String on its own renders as its text, but inside an Array or a Map it renders in double quotes.
A Function and an Opaque render in angle brackets:

```frost
def inf = import('std.math').special_float('inf')
def xs = ['hi', 2.0, len, inf]
print(xs)

[to_string('hi'), to_string(xs) == $'${xs}']
#= {result: ['hi', true], printed: ['[ "hi", 2.0, <Function>, <SpecialFloat: inf> ]']}
```

Other globals convert a value to another type:

| Function | Result | Accepts |
|---|---|---|
| [`global@to_int`] | Int | Int, Float, String |
| [`global@to_float`] | Float | Int, Float, String |
| [`global@to_bytes`] | Bytes | String, Bytes |
| [`global@from_utf8`] | String, decoded from UTF-8 | Bytes |

If the value has an accepted type but its content cannot be converted, the result is `null`:

```frost
[to_int('42'), to_int('4x'), from_utf8(x'6869'), from_utf8(x'ff')]
#= {result: [42, null, 'hi', null]}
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

To get a value's truthiness as a Bool, write `not not x`.

## Value semantics

Values never change (see [`lang.overview`]).
Building a new value from one leaves the original as it was, wherever else it is held:
in another name, in a lambda that captured it, or in the caller that passed it to a function.
So a script cannot tell whether two names hold one value or two equal values,
and never needs to copy a value to protect it from change:

```frost
defn push(xs, x) -> xs + [x]

def a = [1, 2]
def b = a
def peek = fn -> a

def c = push(b, 3)

[a, b, peek(), c]
#= {result: [[1, 2], [1, 2], [1, 2], [1, 2, 3]]}
```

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

[`lang.types.collections`] lists the other globals that build updated collections, such as [`global@dissoc`] to remove Map entries.
