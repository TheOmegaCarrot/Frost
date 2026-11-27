# Collections

Frost has two collection types.
An Array is an ordered sequence of elements.
A Map is a collection of entries, each pairing a key with a value, kept sorted by key.
Both are written as literals, read by indexing, and destructured by patterns in `def` and `match` ([`lang.patterns`]).
Like every value, a collection never changes once made ([`lang.overview`]).
To get a changed collection, make a new one from the old, with `+` ([`lang.operators`]) or with the globals under Related globals, below.

## Arrays

An Array literal is a list of expressions, separated by commas, inside `[]` brackets.
Each expression gives one element, in the order written.
The elements can be of any type, and one Array can mix types, `null` included:

```frost
def xs = [1, 'two', 3.0, null, [4], {five: 5}]
[len(xs), xs[3], xs[4]]
#= {result: [6, null, [4]]}
```

An empty Array is written `[]`.
Arrays can be nested:

```frost
[[], [[]], [1, [2, [3]]]]
#= {result: [[], [[]], [1, [2, [3]]]]}
```

Elements can be any expressions, such as arithmetic, calls, and `if` expressions:

```frost
def n = 4
[n * 2, len('abc'), if n > 3: 'big' else: 'small']
#= {result: [8, 3, 'big']}
```

Inside the brackets, a line break may come before or after any element or comma.
A trailing comma after the last element is allowed.
[`lang.lexical`] has the full rules for line breaks and commas.
For example, an Array is often written with each element on its own line and a trailing comma after the last:

```frost
[
    'first',
    'second',
]
#= {result: ['first', 'second']}
```

Elements on separate lines still need commas between them.
Leaving them out is a common mistake:

```rejected-frost
def xs = [
    1
    2
]
```

Separate elements with exactly one comma; a trailing comma after the last is optional.
There are no empty elements, so `[1,, 2]` and `[, 1]` are rejected.

### Evaluation order

Elements are evaluated left to right.
If one raises an error, the elements after it are not evaluated:

```frost
[print('a'), 1 / 0, print('b')]
#= {raises: 'by zero', printed: ['a']}
```

## Map literals

A Map literal is a list of entries, separated by commas, inside `{}` braces.
Each entry is a key, a colon, and a value.
An empty Map is written `{}`.
Here is a Map with two entries, and an empty Map:

```frost
def point = {x: 1, y: 2}
[point['x'], point['y'], len({})]
#= {result: [1, 2, 0]}
```

A value can be anything.
A key must be a Bool, Int, Float, String, or Bytes (see Map keys, below).

Line breaks and a trailing comma work as in an Array, with one exception: a key and its colon must be on the same line ([`lang.lexical`]).
Entries on separate lines need commas between them, as elements do.

### Name keys

A key written as a name ([`lang.lexical`]), `name: value`, is the String key `'name'`.
This is the usual way to write a String key.
`{a: 1}` and `{['a']: 1}` (a computed key, below) are the same Map:

```frost
{a: 1} == {['a']: 1}
#= {result: true}
```

A name key is the name itself, never the value bound to that name.
With `k` bound to `'a'`, `{k: 1}` has the key `'k'`.
To use the value of `k` as the key, write the computed key `{[k]: 1}`:

```frost
def k = 'a'
[{k: 1}, {[k]: 1}]
#= {result: [{k: 1}, {a: 1}]}
```

`_` and the type names count as names here, so `{_: 1}` and `{Int: 1}` have the keys `'_'` and `'Int'`.
A keyword such as `if`, a `$` placeholder ([`lang.functions`]), and a word with non-ASCII letters are not names.
To use any String that is not a name as a key, such as `'my-key'` or `'if'`, write a computed key.

### Computed keys

A computed key is an expression in `[]` brackets: `[expr]: value`.
The expression's value is the key.
Use a computed key for a key that is not a String, or for a String that is not a name:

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

Any expression can go in the brackets, even one that starts with `[` or `{`.

Every key that is not a name needs the brackets, whether it is a literal or a longer expression.
Keys written as in JSON or Python are rejected:

```rejected-frost
{"name": "Ada"}
{1: 'one'}
```

Write these as `{name: 'Ada'}` and `{[1]: 'one'}`.

### Shorthand entries

A name alone, `{name}`, is short for `{name: name}`: the key `'name'`, holding the value bound to `name`.
Shorthand entries mix freely with other entries:

```frost
def sku = 'A-1'
def price = 30
{sku, qty: 2, price}
#= {result: {sku: 'A-1', qty: 2, price: 30}}
```

A shorthand entry can use any name in scope, including a global:
`{len}` holds the global [`global@len`] under the key `'len'`.
The name must be bound: a name that is not defined is a compile error, not a `null` value.
`_` is never bound, so `{_}` in a Map literal is also a compile error.
(In a Map pattern, `{_}` names the `'_'` key instead; see [`lang.patterns`].)
There is no computed shorthand: `{[1]}` is rejected, and the entry must be written in full, as `{[1]: value}`.

### Duplicate keys

If a key appears more than once in one literal, the last value wins.
Every entry's value is still evaluated, so the effects of the earlier values still happen:

```frost
{a: print('first'), a: 2}
#= {result: {a: 2}, printed: ['first']}
```

A key is the same key however it is written.
A name key, a computed String key, and a shorthand entry with the same name all collide:

```frost
def a = 'shorthand'
[{a: 'named', ['a']: 'computed'}, {a: 'named', a}]
#= {result: [{a: 'computed'}, {a: 'shorthand'}]}
```

### Null values

An entry whose value is `null` is still in the Map.
It is not the same as a missing key, although indexing gives `null` for both.
[`global@has`], called here with `@` threading ([`lang.expressions`]), tells them apart:

```frost
def m = {a: null}

[len(m), m['a'], m['b'], m @ has('a'), m @ has('b')]
#= {result: [1, null, null, true, false]}
```

### Evaluation order

Entries are evaluated in the order written, each key before its value.
A nested literal is finished before the next entry starts:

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

If a key or a value raises an error, the literal stops there, and the entries after it are not evaluated.
A key that raises an error does so before its value is evaluated:

```frost
{
    a: print('a'),
    [1 / 0]: print('value'),
    c: print('c'),
}
#= {raises: 'by zero', printed: ['a']}
```

An invalid key is the exception: see Invalid keys, below, for when it raises an error.

### Braces are a Map, not a block

Braces where an expression belongs are always a Map literal, never a block of statements.
This is true at the start of a statement too.
So `{ y }` is a Map with one shorthand entry, and `{ y + 1 }` is rejected:

```rejected-frost
def y = 1
{ y + 1 }
```

To group statements where an expression belongs, write a `do` expression ([`lang.expressions`]):

```frost
def y = 1
do { y + 1 }
#= {result: 2}
```

The braces of a `do` expression hold statements, never Map entries, so `do { k: 1 }` is rejected.
Write a Map without `do`.

Outside a `do` expression, braces hold a block only as a lambda's body after `->`.
Even there, braces that are empty or begin like a Map entry, as in `fn -> {a: 1}` or `fn -> {name}`, are a Map.
[`lang.functions`] gives the exact rule.

A field access or indexing can follow a Map literal, even at the start of a statement:

```frost
{a: [1, 2]}.a[1]
#= {result: 2}
```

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

A key of any other type (Null, Array, Map, Function, or Opaque; see [`lang.types`]) raises an error:

```frost
{[null]: 1}
#= {raises: 'Map key'}
```

A literal raises this error only after every entry has been evaluated, so the later entries still run:

```frost
{
    [null]: 1,
    b: print('evaluated'),
}
#= {raises: 'Map key', printed: ['evaluated']}
```

The delay covers only the literal's own keys.
A nested literal is evaluated as a whole, like any other key or value, so its invalid key raises an error at once, before the outer literal's later entries:

```frost
{a: {[null]: 1}, b: print('outer')}
#= {raises: 'Map key', printed: []}
```

A literal used as a statement is still built, even though its value is unused ([`lang.overview`]), so an invalid key in it still raises an error.

Looking up a key of an invalid type raises an error too (see Map indexes, below).

### Distinct keys

Two keys are the same key when they are equal by `==` ([`lang.operators`]), and only then.
So keys of different types are always different keys, and keys of the same type must match exactly:

| Keys | Different because |
|---|---|
| `true` and `1` | Bool is not Int |
| `1` and `1.0` | Int is not Float ([`lang.types.numbers`]) |
| `'1'` and `1` | a String of digits is not an Int |
| `'a'` and `x'61'` | String is not Bytes ([`lang.types.text`]) |
| `0.0` and `-0.0` | the two zeros are different Floats ([`lang.types.numbers`]) |
| `0.1 + 0.2` and `0.3` | Float keys compare exactly, and `0.1 + 0.2` is not exactly `0.3` |
| `'a'` and `'A'` | String keys are case-sensitive |
| `'\u{e9}'` and `'e\u{301}'` | String keys are not normalized, though both show as the same accented letter |
| `'a'` and `'a\0'` | a NUL is a character like any other |

These five keys are all different:

```frost
def m = {
    [true]: 'Bool',
    [1]: 'Int',
    [1.0]: 'Float',
    ['1']: 'String',
    [x'31']: 'Bytes',
}

[len(m), m[1], m[1.0], m['1']]
#= {result: [5, 'Int', 'Float', 'String']}
```

So a lookup with a key that is not exactly equal finds nothing:

```frost
[{[1]: 'x'}[1.0], {[0.1 + 0.2]: 'sum'}[0.3]]
#= {result: [null, null]}
```

### Key order

A Map's entries are always sorted by key.
The order in which entries were written or added does not matter.
Two Maps with the same entries are equal, and they display and iterate in the same order:

```frost
[{c: 3, a: 1, b: 2} @ keys(), {b: 1, a: 2} == {a: 2, b: 1}]
#= {result: [['a', 'b', 'c'], true]}
```

Keys sort first by type, then by value within each type:

| Rank | Type | Order within the type |
|---|---|---|
| 1 | Bool | `false`, then `true` |
| 2 | Int | numeric, negative first |
| 3 | Float | numeric, negative first; `-0.0` before `0.0` |
| 4 | String | by code point: the empty String first, a String before longer ones that start with it, uppercase ASCII before lowercase, ASCII before other characters |
| 5 | Bytes | octet by octet, unsigned: the empty Bytes first, a Bytes before longer ones that start with it, `x'ff'` last |

```frost
def m = {
    ['b']: 1,
    [x'00']: 2,
    [2]: 3,
    [1.5]: 4,
    [true]: 5,
    [false]: 6,
    ['a']: 7,
    [-3]: 8,
}

m @ keys()
#= {result: [false, true, -3, 2, 1.5, 'a', 'b', x'00']}
```

Every Int key comes before every Float key, whatever their values.
This holds even though `<` compares an Int with a Float by value ([`lang.operators`]):

```frost
def m = {[0.5]: 'a', [100]: 'b', [-7.5]: 'c', [-5]: 'd'}
[m @ keys(), 100 < 0.5]
#= {result: [[-5, 100, -7.5, 0.5], false]}
```

The two zeros are different keys, and `-0.0` comes first:

```frost
def m = {[0.0]: 'positive', [-0.0]: 'negative'}
[len(m), m @ keys(), m[-0.0]]
#= {result: [2, [-0.0, 0.0], 'negative']}
```

String keys sort by code point, not alphabetically:

```frost
{['b']: 1, ['B']: 2, ['ab']: 3, ['a']: 4, ['']: 5, ['\u{e9}']: 6} @ keys()
#= {result: ['', 'B', 'a', 'ab', 'b', '\u{e9}']}
```

Key order holds however a Map is made, whether by a literal or by merging with `+`.
Everything that walks through a Map's entries follows it:
[`global@keys`], [`global@values`], [`global@map`], [`global@filter`], [`global@reduce`], [`global@each`],
and the display by [`global@to_string`], which interpolation and [`global@print`] use.

```frost
def merged = {[3]: 'c', [1]: 'a'} + {[4]: 'd', [2]: 'b'}
[merged @ values(), to_string({b: 1, a: 2})]
#= {result: [['a', 'b', 'c', 'd'], '{ ["a"]: 2, ["b"]: 1 }']}
```

In a Map's String form, every key is written in brackets, and a String key in double quotes ([`lang.types`]).

## Indexing

Indexing, written `x[k]`, reads an element of an Array or the value of an entry in a Map.
The target `x` and the index `k` can be any expressions.
Indexing is a postfix operation (see [`lang.expressions`] and [`lang.operators`]), and it can be chained:

```frost
def grid = [[1, 2], [3, 4]]
def k = 'a'
[grid[1][0], grid[2 - 1][1], {a: {b: [5]}}[k]['b'][0], [10, 20][1]]
#= {result: [3, 4, 5, 20]}
```

Indexing only reads a value.
Assigning to `x[k]` is rejected; to get a changed collection, use `+` or the globals under Related globals, below.

A space may come before the `[`, but the `[` must be on the same line as the target ([`lang.lexical`]).

### Array indexes

An Array index is an Int.
The first element is at index `0`.
A negative index counts back from the end: `-1` is the last element.
Any Int is accepted as an index, and one out of range, at either end, gives `null`:

```frost
def xs = [10, 20, 30]
[xs[0], xs[2], xs[-1], xs[-3], xs[3], xs[-4], [][0]]
#= {result: [10, 30, 30, 10, null, null, null]}
```

An element that is `null` and an index out of range both give `null` ([`global@has`] tells them apart).

An index of any other type raises an error, even on an empty Array.
The index is never converted, so a whole Float such as `1.0` or a String of digits such as `'1'` raises an error too:

```frost
[10, 20, 30][1.0]
#= {raises: 'index Array'}
```

### Map indexes

A Map index is a key.
It reads the value of the entry with that key, or `null` if there is no such entry:

```frost
def m = {name: 'Ada', [1]: 'one'}
[m['name'], m[1], m['age'], {}['a']]
#= {result: ['Ada', 'one', null, null]}
```

A lookup finds a key by the rule in Distinct keys, above, so `{[1]: 'x'}[1.0]` is `null`.
A Map is never read by position.
A negative Int is an ordinary key: it finds only the entry with that Int as its key:

```frost
def m = {[-1]: 'minus one', [0]: 'zero', [5]: 'five'}
[m[-1], m[1], {[2]: 'two'}[-1]]
#= {result: ['minus one', null, null]}
```

A key of an invalid type raises an error, as it does in a literal (see Map keys, above), even on an empty Map:

```frost
{a: 1}[null]
#= {raises: 'Map key'}
```

Field access, `m.name`, also reads a String key.
Unlike indexing, it raises an error for a missing key: see [`lang.expressions`].

### Index errors

Only Arrays and Maps can be indexed.
Indexing any other value (a String, Bytes, Int, Float, Bool, `null`, Function, or Opaque) raises an error:

```frost
'abc'[0]
#= {raises: 'Cannot index'}
```

A missing key or an out-of-range index gives `null`, but indexing that `null` again raises an error:

```frost
{a: 1}['nope']['deeper']
#= {raises: 'Cannot index'}
```

[`global@dig`] follows a path of keys and indexes, and gives `null` if any step is missing.

The target is evaluated first, then the index, then the lookup.
So an error in the target or the index is raised before the lookup checks any types:

```frost
5[1 / 0]
#= {raises: 'by zero'}
```

A literal target is built in full before the lookup.
So an error in an element that the index does not pick still raises:

```frost
[1, {[null]: 1}][0]
#= {raises: 'Map key'}
```

### Taking part of an Array

Indexing reads one element.
To take part of an Array, use the globals [`global@slice`], [`global@take`], and [`global@drop`]:

```frost
def xs = [1, 2, 3, 4]
[xs @ slice(1, 3), xs @ take(2), xs @ drop(2)]
#= {result: [[2, 3], [1, 2], [3, 4]]}
```

There is no slice or range syntax inside the brackets, as some languages have:

```rejected-frost
xs[1:3]
xs[1..3]
```

The brackets also hold exactly one expression, so `xs[0, 1]` is rejected.
To read several elements, index once for each, as in `[xs[0], xs[1]]`.

## Length, truthiness, and operators

The length of a collection, given by [`global@len`], counts its top-level elements or entries:

```frost
[len([[1, 2], [3]]), len({a: {b: 1, c: 2}}), len([]), len({})]
#= {result: [2, 1, 0, 0]}
```

Empty collections are truthy ([`lang.expressions`] defines truthiness).

`+` joins two Arrays and merges two Maps.
`==` compares collections by their contents, and `<` orders Arrays.
[`lang.operators`] covers all three.

## Coming from other languages

Some collection forms from other languages are written differently in Frost:

- There are no tuples and no set literals. Use an Array, such as `[1, 2]`.
- There is no spread in a literal, such as `[...xs]` or `{**m}`. Combine collections with `+`. (A call has no spread either; see [`lang.expressions`].)
- There are no comprehensions ([`lang.overview`]). Use [`global@map`] and [`global@filter`].
- A Map entry is always written `key: value`, never `key = value` or `key => value`.

For example, using `@` threading ([`lang.expressions`]) and abbreviated lambdas such as `$($ * 2)` ([`lang.functions`]):

```frost
def xs = [1, 2, 3]
def m = {a: 1}

[[0] + xs, m + {b: 2}, xs @ filter($($ > 1)) @ map($($ * 2))]
#= {result: [[0, 1, 2, 3], {a: 1, b: 2}, [4, 6]]}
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
