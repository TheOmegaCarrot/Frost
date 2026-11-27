# Collections

Frost has two collection types.
An Array is an ordered sequence of elements.
A Map is a collection of entries, each pairing a key with a value, kept sorted by key.
Both are written as literals, read by indexing, and destructured by patterns in `def` and `match` ([`lang.patterns`]).
Like every value, a collection never changes once made ([`lang.overview`]):
a new collection is made from old ones, as with `+` ([`lang.operators`]) or the globals under Related globals, below.

## Arrays

An Array literal is a comma-separated list of expressions enclosed in `[]` brackets.
Each expression's value is one element, in the order written.
Elements may be of any types, mixed freely, `null` included:

```frost
def xs = [1, 'two', 3.0, null, [4], {five: 5}]
[len(xs), xs[3], xs[4]]
#= {result: [6, null, [4]]}
```

An empty Array is written `[]`.
Arrays nest:

```frost
[[], [[]], [1, [2, [3]]]]
#= {result: [[], [[]], [1, [2, [3]]]]}
```

Elements are any expressions, such as arithmetic, calls, and `if` expressions:

```frost
def n = 4
[n * 2, len('abc'), if n > 3: 'big' else: 'small']
#= {result: [8, 3, 'big']}
```

A literal may span lines.
A trailing comma is permitted.
[`lang.lexical`] gives the rules for both:

```frost
[
    'first',
    'second',
]
#= {result: ['first', 'second']}
```

### Evaluation order

Elements evaluate left to right.
If one raises an error, the elements after it are not evaluated:

```frost
[print('a'), 1 / 0, print('b')]
#= {raises: 'Division by zero', printed: ['a']}
```

### Rejected Array forms

Elements are separated by exactly one comma.
There is no empty element: Frost has no implicit `null` hole.

| Form | Error |
|---|---|
| `[1 2]` (missing comma) | expected `,` or `]` |
| `[1,, 2]` (double comma) | expected an expression |
| `[, 1]` (leading comma) | expected an expression |
| `[,]` (lone comma; the empty Array is `[]`) | expected an expression |
| `[1, 2)` (mismatched closer) | expected `,` or `]` |
| `[1, 2` (unclosed) | expected `,` or `]`, and the `[` is not closed |

Elements on separate lines still need their commas:

```rejected-frost
def xs = [
    1
    2
]
```

The error is "expected `,` or `]`", with the help "separate Array elements with `,`, even across lines".

## Map literals

A Map literal is a comma-separated list of entries enclosed in `{}` braces.
Each entry is a key, a colon, and a value.
An empty Map is written `{}`.

```frost
def point = {x: 1, y: 2}
[point['x'], point['y'], len({})]
#= {result: [1, 2, 0]}
```

A literal may span lines.
A trailing comma is permitted ([`lang.lexical`]).
Any value may be a Map's value; the keys are restricted (see Map keys, below).

### Name keys

A key written as a name, `name: value`, is the String key `'name'`.
`{a: 1}` and `{['a']: 1}` are the same Map:

```frost
{a: 1} == {['a']: 1}
#= {result: true}
```

A name key is the name itself, never the value bound to that name.
With `k` bound to `'a'`, `{k: 1}` has the key `'k'`, and the computed key `{[k]: 1}` has the key `'a'`:

```frost
def k = 'a'
[{k: 1}, {[k]: 1}]
#= {result: [{k: 1}, {a: 1}]}
```

A name key is spelled like a name ([`lang.lexical`]).
`_` and the type names are spelled like names, so `{_: 1}` and `{Int: 1}` are the keys `'_'` and `'Int'`.
A keyword is not a name ([`lang.lexical`]), so it cannot be a name key.
A `$` placeholder ([`lang.functions`]) is not a name either.
A String key that is not a name, such as `'my-key'` or `'if'`, is written as a computed key.

### Computed keys

A computed key is an expression in `[]` brackets: `[expr]: value`.
Its value is the key.
It is the way to write a key of a type other than String, or a String that is not a name:

```frost
def m = {
    [1 + 1]: 'two',
    [true]: 'yes',
    ['my-key']: 'dashed',
    ['if']: 'keyword',
}
[m[2], m[true], m['my-key'], m['if']]
#= {result: ['two', 'yes', 'dashed', 'keyword']}
```

The expression may itself begin with a bracket or brace:
`[[1, 2][0]]` is the key `1`, and `[{a: 'b'}.a]` is the key `'b'`.

```frost
{[[1, 2][0]]: 'x', [{a: 'b'}.a]: 'z'}
#= {result: {[1]: 'x', b: 'z'}}
```

### Shorthand entries

A name alone, `{name}`, is shorthand for `{name: name}`: the key `'name'`, holding the value bound to `name`.
Shorthand entries mix freely with other entries:

```frost
def sku = 'A-1'
def price = 30
{sku, qty: 2, price}
#= {result: {sku: 'A-1', qty: 2, price: 30}}
```

A shorthand entry reads any name in scope, a global included:
`{len}` holds the global [`global@len`] under the key `'len'`.
A shorthand entry of a name that is not defined is a compile error ("`missing` is not defined"), not a `null` value.
In a Map literal, `{_}` is that error too, since `_` is never bound; in a Map pattern it names the `'_'` key ([`lang.patterns`]).
A keyword, a `$` placeholder, or a non-ASCII word cannot be a shorthand entry ([`lang.lexical`]).

A shorthand entry has no computed form: `{[1]}` is rejected (see Rejected Map forms, below).

### Duplicate keys

A key repeated in one literal keeps its last value.
Every entry's value is still evaluated, so the effects of a replaced value still happen:

```frost
{
    a: do {
        print('first')
        1
    },
    a: 2,
}
#= {result: {a: 2}, printed: ['first']}
```

A key is the same however it is spelled: a name key, a computed String, and a shorthand entry of one name all collide:

```frost
def a = 'shorthand'
[{a: 'named', ['a']: 'computed'}, {a: 'named', a}]
#= {result: [{a: 'computed'}, {a: 'shorthand'}]}
```

### Null values

An entry whose value is `null` is present in the Map.
It differs from a missing key, though an index reads `null` for both ([`global@has`] tells them apart):

```frost
def m = {a: null}
[len(m), m['a'], m['b'], has(m, 'a'), has(m, 'b')]
#= {result: [1, null, null, true, false]}
```

### Evaluation order

Entries evaluate in the order written, each key before its value.
A nested literal is complete before the next entry begins:

```frost
defn note(label, v) -> {
    print(label)
    v
}
{
    [note('key 1', 1)]: [note('x', 'x'), note('y', 'y')],
    [note('key 2', 2)]: note('z', 'z'),
}
#= {result: {[1]: ['x', 'y'], [2]: 'z'}, printed: ['key 1', 'x', 'y', 'key 2', 'z']}
```

If a key or a value raises an error, the literal stops there: the entries after it are not evaluated.
A key that raises is raised before its value is evaluated:

```frost
{
    a: print('a'),
    [1 / 0]: print('value'),
    c: print('c'),
}
#= {raises: 'Division by zero', printed: ['a']}
```

An invalid key is different: it raises only once every entry has evaluated (see Invalid keys, below).

### Braces are a Map, not a block

Braces where an expression belongs are a Map literal, never a block of statements.
This holds at the start of a statement too.
A field access or index may follow the literal:

```frost
{a: [1, 2]}.a[1]
#= {result: 2}
```

`{ y }` is a shorthand entry.
`{ y + 1 }` is rejected:

```rejected-frost
def y = 1
{ y + 1 }
```

The error is "expected `,` or `}`", with the help "`{` starts a Map here; for a block of statements, use `do { ... }`".
A block of statements in expression position is a `do` expression ([`lang.expressions`]):

```frost
def y = 1
do { y + 1 }
#= {result: 2}
```

The braces of a `do` expression hold statements, never a Map:

```rejected-frost
do { 'k': 1 }
```

The error is "expected a line break or `;`", with the help "a `do` block holds statements; a Map is written without `do`, like `{k: ...}`".

Apart from a `do` expression's braces, braces hold a block only as a lambda's body; [`lang.functions`] sets out when even those are a Map.

### Rejected Map forms

| Form | Error | Help |
|---|---|---|
| `{foo 1}` (missing colon) | expected `,` or `}` | |
| `{foo:}` (missing value) | expected an expression | |
| `{[1]}` (computed key without value) | expected `:` | a Map entry is written `key: value` |
| `{a: 1,, b: 2}` (double comma) | expected a name or `[` | |
| `{,}` (lone comma) | expected a name or `[` | an empty Map is written `{}` |
| `{a: 1` (unclosed) | expected `,` or `}`, and the `{` is not closed | |
| `{ключ: 1}` (non-ASCII name key) | unexpected character | Frost names use only ASCII letters, digits, and `_` |

## Map keys

A Map key is a Bool, Int, Float, String, or Bytes:

```frost
def m = {
    [true]: 'Bool',
    [1]: 'Int',
    [1.5]: 'Float',
    ['s']: 'String',
    [x'00']: 'Bytes',
}
[m[true], m[1], m[1.5], m['s'], m[x'00']]
#= {result: ['Bool', 'Int', 'Float', 'String', 'Bytes']}
```

### Invalid keys

A key of any other type (Null, Array, Map, Function, or Opaque) raises an error, naming the type:
"Type Null is not a valid Map key".

```frost
{[null]: 1}
#= {raises: 'Type Null is not a valid Map key'}
```

A literal raises for an invalid key only once every entry has evaluated, so the entries after it still run:

```frost
{
    [null]: 1,
    b: print('evaluated'),
}
#= {raises: 'not a valid Map key', printed: ['evaluated']}
```

A nested literal is one complete value of the literal around it.
An invalid key in a nested literal raises as soon as the nested literal is built, before the outer literal's later entries:

```frost
{a: {[null]: 1}, b: print('outer')}
#= {raises: 'not a valid Map key', printed: []}
```

A literal used as a statement is built even though its value is discarded ([`lang.overview`]), so an invalid key in it still raises:

```frost
{[[]]: 1}
42
#= {raises: 'Type Array is not a valid Map key'}
```

Looking up a key of an invalid type raises too (see Map indexes, below).

### Distinct keys

Keys are distinct across types and exact within a type.
Two keys are the same key exactly when they are equal by `==` ([`lang.operators`]):

| Keys | Distinct because |
|---|---|
| `true` and `1` | Bool is not Int |
| `1` and `1.0` | Int is not Float ([`lang.types.numbers`]) |
| `'1'` and `1` | a String of digits is not an Int |
| `'a'` and `x'61'` | String is not Bytes ([`lang.types.text`]) |
| `0.0` and `-0.0` | the zeros are different Floats ([`lang.types.numbers`]) |
| `0.1 + 0.2` and `0.3` | a Float key is its exact value |
| `'a'` and `'A'` | String keys are case-sensitive |
| `'\u{e9}'` and `'e\u{301}'` | String keys are not normalized, though both display as the same accented letter |
| `'a'` and `'a\0'` | a NUL is a character like any other |

```frost
def m = {[true]: 'Bool', [1]: 'Int', [1.0]: 'Float', ['1']: 'String', [x'31']: 'Bytes'}
[len(m), m[1], m[1.0], m['1'], {[1]: 'x'}[1.0], {[0.1 + 0.2]: 'sum'}[0.3]]
#= {result: [5, 'Int', 'Float', 'String', null, null]}
```

### Key order

A Map's entries are always in sorted key order.
The order the entries were written or added in does not matter.
Two Maps with the same entries are equal, and they render and iterate alike:

```frost
[keys({c: 3, a: 1, b: 2}), {b: 1, a: 2} == {a: 2, b: 1}]
#= {result: [['a', 'b', 'c'], true]}
```

Keys sort first by type, then by value within a type:

| Rank | Type | Order within the type |
|---|---|---|
| 1 | Bool | `false`, then `true` |
| 2 | Int | numeric, negative first |
| 3 | Float | numeric, negative first; `-0.0` before `0.0` |
| 4 | String | by code point: the empty String first, a prefix before its extensions, uppercase ASCII before lowercase, ASCII before other characters |
| 5 | Bytes | byte by byte, unsigned: the empty Bytes first, a prefix before its extensions, `x'ff'` last |

```frost
keys({
    ['b']: 1,
    [x'00']: 2,
    [2]: 3,
    [1.5]: 4,
    [true]: 5,
    [false]: 6,
    ['a']: 7,
    [-3]: 8,
})
#= {result: [false, true, -3, 2, 1.5, 'a', 'b', x'00']}
```

Every Int key precedes every Float key, whatever their values, although `<` compares an Int with a Float by value ([`lang.operators`]):

```frost
[keys({[0.5]: 'a', [100]: 'b', [-7.5]: 'c', [-5]: 'd'}), 100 < 0.5]
#= {result: [[-5, 100, -7.5, 0.5], false]}
```

The two zeros are distinct keys, and `-0.0` comes first:

```frost
def m = {[0.0]: 'positive', [-0.0]: 'negative'}
[len(m), keys(m), m[-0.0]]
#= {result: [2, [-0.0, 0.0], 'negative']}
```

String keys sort by code point, not alphabetically:

```frost
keys({['b']: 1, ['B']: 2, ['ab']: 3, ['a']: 4, ['']: 5, ['\u{e9}']: 6})
#= {result: ['', 'B', 'a', 'ab', 'b', '\u{e9}']}
```

Key order holds however a Map is made, by a literal or by merging with `+`.
Everything that walks a Map's entries follows it:
[`global@keys`], [`global@values`], [`global@map`], [`global@filter`], [`global@reduce`], [`global@each`],
and the rendering by [`global@to_string`], which interpolation and [`global@print`] use.

```frost
def merged = {[3]: 'c', [1]: 'a'} + {[4]: 'd', [2]: 'b'}
[values(merged), to_string({b: 1, a: 2})]
#= {result: [['a', 'b', 'c', 'd'], '{ ["a"]: 2, ["b"]: 1 }']}
```

## Indexing

An index, `x[k]`, reads an element of an Array or the value of an entry of a Map.
The target `x` and the index `k` are any expressions.
An index is a postfix operation (see [`lang.expressions`] and [`lang.operators`]).
Indexes chain:

```frost
def grid = [[1, 2], [3, 4]]
def k = 'a'
[grid[1][0], grid[2 - 1][1], {a: {b: [5]}}[k]['b'][0], [10, 20][1]]
#= {result: [3, 4, 5, 20]}
```

The target evaluates first, then the index, then the lookup.
A literal target is built in full, so an error in an element the index does not pick still raises:

```frost
[1, {[null]: 1}][0]
#= {raises: 'Type Null is not a valid Map key'}
```

An index only reads: assigning to one is rejected ([`lang.types`] shows how to update a collection).

Spaces and line breaks around an index follow [`lang.lexical`].

### Array indexes

An Array index is an Int.
The first element is at index `0`.
A negative index counts from the end: `-1` is the last element.
An index out of range in either direction gives `null`:

```frost
def xs = [10, 20, 30]
[xs[0], xs[2], xs[-1], xs[-3], xs[3], xs[-4], [][0]]
#= {result: [10, 30, 30, 10, null, null, null]}
```

Every Int is a valid index; the largest and smallest Ints are out of range for any Array.
An element that is `null` and an index out of range both read `null` ([`global@has`] tells them apart).

An index of any other type raises an error, naming the type, even when the Array is empty.
No index is converted: a whole Float and a String of digits raise too.

```frost
[10, 20, 30][1.0]
#= {raises: 'Cannot index Array with value of type Float'}
```

### Map indexes

A Map index is a key.
It reads the entry's value, or `null` if the key is missing:

```frost
def m = {name: 'Ada', [1]: 'one'}
[m['name'], m[1], m['age'], {}['a']]
#= {result: ['Ada', 'one', null, null]}
```

A lookup matches keys, never values, by the rule in Distinct keys (above): `{[1]: 'x'}[1.0]` is `null`.
A negative Int is an ordinary key: it finds the entry keyed by that Int.
A Map is never read by position:

```frost
def m = {[-1]: 'minus one', [0]: 'zero', [5]: 'five'}
[m[-1], m[1], {[2]: 'two'}[-1]]
#= {result: ['minus one', null, null]}
```

A key of an invalid type raises an error, as it does in a literal (Map keys, above), even when the Map is empty:

```frost
{a: 1}[null]
#= {raises: 'Type Null is not a valid Map key'}
```

Field access, `m.name`, also reads a String key, but raises for a missing key where an index gives `null`: see [`lang.expressions`].

### Index errors

Only Arrays and Maps can be indexed.
Indexing any other value (a String, Bytes, Int, Float, Bool, `null`, Function, or Opaque) raises an error, naming the type:
"Cannot index value of type String".

```frost
'abc'[0]
#= {raises: 'Cannot index value of type String'}
```

A missing key or an out-of-range index gives `null` at its own step only.
Indexing that `null` again raises:

```frost
{a: 1}['nope']['deeper']
#= {raises: 'Cannot index value of type Null'}
```

[`global@dig`] follows a path of keys and indexes, giving `null` where a step is missing.

An error in the target or the index is raised before the lookup checks any type:

```frost
def zero = 0
5[1 / zero]
#= {raises: 'Division by zero'}
```

### No slices

An index holds one expression.
There is no slice or range syntax inside an index, and no comma-separated list of indexes:

```rejected-frost
xs[1:3]
xs[1..3]
xs[0, 1]
```

The first two are rejected with the help "Frost has no slice syntax; use `slice(xs, start, end)`, or `take` and `drop`".
The third is rejected with "expected `]`".
The globals [`global@slice`], [`global@take`], and [`global@drop`] take part of an Array:

```frost
def xs = [1, 2, 3, 4]
[slice(xs, 1, 3), take(xs, 2), drop(xs, 2)]
#= {result: [[2, 3], [1, 2], [3, 4]]}
```

## Length, truthiness, and operators

The length of a collection, given by [`global@len`], counts its top-level elements or entries:

```frost
[len([[1, 2], [3]]), len({a: {b: 1, c: 2}}), len([]), len({})]
#= {result: [2, 1, 0, 0]}
```

Empty collections are truthy ([`lang.expressions`] defines truthiness).

`+` concatenates two Arrays and merges two Maps.
`==` compares collections by their contents, and `<` orders Arrays.
All three are set out on [`lang.operators`].

## Forms from other languages

Frost rejects these forms, and the diagnostic's help names the Frost form:

| Form | Help |
|---|---|
| `{"name": "x"}` (a quoted key, as in JSON) | a Map key that is a name needs no quotes, like `{name: ...}` |
| `{1: 2}` (a literal key without brackets: an Int, Float, Bool, Bytes, or a String that is not a name) | a Map key that is not a name goes in brackets: `{[1]: ...}`, naming the key written |
| `{x + y: 1}` (a computed key without brackets) | a computed key goes in brackets, like `{[x + y]: ...}` |
| `{a = 1}`, `{a => 1}` | a Map entry is written `key: value` |
| `{1, 2, 3}` (a set literal) | Frost has no set literal; use an Array, like `[1, 2, 3]` |
| `[...xs, 4]`, `{...m, b: 2}`, `{**m, b: 2}` (spread) | Frost has no spread; combine with `+`, like `xs + ys` or `m + {k: v}` |
| `(1, 2)` (a tuple) | Frost has no tuples; use an Array, like `[1, 2]` |
| `[x * 2 for x in xs]` (a comprehension; see [`lang.overview`]) | Frost has no comprehensions; use `map` and `filter`, like `map(xs, fn x -> ...)` |
| Map entries on separate lines without commas | separate Map entries with `,`, even across lines |

The Frost form of a spread:

```frost
def xs = [1, 2, 3]
def m = {a: 1}
[[0] + xs, m + {b: 2}]
#= {result: [[0, 1, 2, 3], {a: 1, b: 2}]}
```

## Related globals

These globals work with collections; each entry has the details.

| Global | Purpose |
|---|---|
| [`global@len`] | the number of elements or entries |
| [`global@keys`], [`global@values`] | a Map's keys or values, in key order |
| [`global@has`] | whether a key or index is present |
| [`global@index`] | a function reading one key or index |
| [`global@dig`] | a value at a path of keys and indexes, or `null` |
| [`global@dig_set`], [`global@dig_update`] | a new value with the value at a path of keys and indexes replaced, or updated by a function |
| [`global@dissoc`] | a Map without the given keys |
| [`global@deep_merge`] | merging two Maps, nested Maps included |
| [`global@map_keys`], [`global@map_values`] | a Map with each key or each value transformed by a function |
| [`global@to_entries`], [`global@from_entries`] | a Map as an Array of `{key, value}` Maps, and back |
| [`global@slice`], [`global@take`], [`global@drop`] | part of an Array, String, or Bytes |
| [`global@range`] | an Array of evenly spaced Ints |
| [`global@contains`] | whether an Array, String, or Bytes holds a value |
| [`global@map`], [`global@filter`], [`global@reduce`], [`global@each`] | walking a collection's elements or entries |
