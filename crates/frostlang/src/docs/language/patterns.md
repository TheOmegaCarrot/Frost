# Patterns

A pattern describes the shape a value must have and names the parts of it to bind.
`match` arms and `def` statements share one pattern grammar, described here.

## Where patterns appear

A pattern appears in two places:

- each arm of a `match` expression, before its `=>` (see [`lang.expressions`]);
- a `def` statement, before its `=` (see [`lang.bindings`]), including `export def` (see [`lang.modules`]).

The same pattern matches the same values and binds the same names in both:

```frost
def point = {x: 3, y: 4}
def {x, y} = point
def from_def = [x, y]
def from_match = match point {
    {x, y} => [x, y],
}
from_def == from_match
#= {result: true}
```

The two differ when the value does not match.
In a `match`, the next arm is tried.
A `def` raises an error ([`lang.errors`]):

```frost
def [a, b] = [1, 2, 3]
a + b
#= {raises: 'Pattern does not match'}
```

A lambda's parameters are names, not patterns (see [`lang.functions`]).

## Pattern forms

| Form | Example | Matches | Binds |
|---|---|---|---|
| Name | `x` | any value | the value to `x` |
| Discard | `_` | any value | nothing |
| Type constraint | `n is Int`, `_ is Numeric` | a value of that type or type category | the value to `n`, or nothing |
| Literal | `42`, `-1.5`, `'hi'`, `x'00ff'`, `true`, `null` | a value equal to the literal | nothing |
| Format String | `$'id-${n}'` | a String equal to the formatted String | nothing |
| Value pattern | `(limit)`, `(a + 1)` | a value equal to the expression's value | nothing |
| Array pattern | `[a, b]`, `[]` | an Array of exactly that many elements, each matching | the names its elements bind |
| Rest binding | `[a, ...rest]` | an Array of at least that many elements | the remaining elements, as an Array |
| Map pattern | `{name, age: a}`, `{[k]: v}` | a Map holding every key named, each value matching | the names its entries bind |
| Optional Map key | `{nick?}`, `{port?: p}` | a Map, with or without that key | the value, or `null` when the key is absent |
| Whole-value binding | `[a, b] as pair`, `{name} as person` | what the Array or Map pattern matches | the whole value too |
| Alternative | `1 \| 2 \| 3`, `[x] \| {x}` | a value any branch matches | the matching branch's names |

Nothing else is a pattern.
An expression such as `a + 1`, `not x`, or a lambda is a compile error in a pattern.
Inside parentheses, it is a value pattern.

Array and Map patterns hold patterns, so every form nests inside them at any depth:

```frost
def data = {
    users: [
        {name: 'alice', tags: ['admin', 'staff']},
        {name: 'bob', tags: []},
    ],
}
match data {
    {users: [{name, tags: [role, ..._]}, ..._]} => $'${name} is ${role}',
    _ => 'no match',
}
#= {result: 'alice is admin'}
```

## Names and the discard

A name matches any value and binds it:

```frost
match [1, 2] {
    pair => pair,
}
#= {result: [1, 2]}
```

The discard, `_`, matches any value and binds nothing.
It may appear any number of times in a pattern:

```frost
def [_, second, _] = ['a', 'b', 'c']
second
#= {result: 'b'}
```

`_` is not a name (see [`lang.lexical`]).

A bare name in a pattern always binds; it never compares the value with an existing binding of that name.
To compare the value with an existing binding, write a value pattern, `(name)`:

```frost
def expected = 'admin'
[
    match 'guest' { expected => ['bound', expected] },
    match 'guest' { (expected) => 'equal', _ => 'not equal' },
]
#= {result: [['bound', 'guest'], 'not equal']}
```

Where a new binding may reuse a name already bound is a rule of scope (see [`lang.bindings`]).

A type name written alone in a pattern, such as `String`, is a name too (see [`lang.lexical`]): it binds the value and tests nothing.

A pattern may bind each name only once, counting every nested part, the rest binding, and the `as` name.
Binding one twice is a compile error ("`a` is already bound"):

```rejected-frost
match [1, [2]] {
    [a, [a]] => a,
}
```

Abbreviated lambda placeholders (`$`, `$1` to `$9`, `$$`) are never names in a pattern (see [`lang.functions`]).

## Type constraints

A type constraint is a name or the discard followed by `is` and a type name or type category name.
It matches when the value's type is that type, or belongs to that type category, and binds the value unchanged:

```frost
defn describe(v) -> match v {
    n is Int => $'Int ${n}',
    _ is String => 'some String',
    _ is Nonnull => 'something else',
    null => 'nothing',
}
[describe(7), describe('hi'), describe([1]), describe(null)]
#= {result: ['Int 7', 'some String', 'something else', 'nothing']}
```

In a `def`, a value of another type does not match, and the `def` raises an error:

```frost
def s is String = 5
s
#= {raises: 'expected a String'}
```

The constraints are the type names and the type category names (see [`lang.types`]).
A type name matches a value of that type:

| Constraint | Matches |
|---|---|
| `Null` | `null` |
| `Bool` | `true` and `false` |
| `Int` | an Int |
| `Float` | a Float |
| `String` | a String |
| `Bytes` | a Bytes |
| `Array` | an Array |
| `Map` | a Map |
| `Function` | a function |
| `Opaque` | an Opaque |

A type category name, `Primitive`, `Numeric`, `Structured`, `Flat`, or `Nonnull`, matches a value of any type in that category ([`lang.types`] lists each category's types).

`Bool` and `Nonnull` both match `false`: a type constraint tests the type, not [truthiness](frost:lang.expressions).

```frost
map([null, false, 0, 1.5, 'a'], fn v -> match v {
    _ is Nonnull => 'nonnull',
    _ => 'null',
})
#= {result: ['null', 'nonnull', 'nonnull', 'nonnull', 'nonnull']}
```

A constraint goes after a name or `_` wherever one appears: at the top of a pattern, as an element, as an entry's value, and in Map shorthand, `{n is Int}` (see Map patterns, below):

```frost
match {id: 7, tags: ['a']} {
    {id is Int, tags: [first is String, ..._]} => [id, first],
}
#= {result: [7, 'a']}
```

A constraint cannot follow anything else: an Array or Map pattern, a literal, a value pattern, a rest binding, or an `as` name.
Each is a compile error.
A Map or Array pattern already tests the type; to also bind the whole value, use `as`.

A pattern takes one constraint; a second, as in `n is Int is Float`, is a compile error.
To match several types, write an alternative in which every branch carries its own constraint:

```frost
match 2.5 {
    n is Int | n is Float => n * 2,
    _ => 'not a number',
}
#= {result: 5.0}
```

`n is Int | Float` is a compile error: its second branch, `Float`, is a name that binds, and the branches bind different names.
`n is Int or Float` is a compile error whose help reads "pattern alternatives are separated by `|`, each with its own test".

There is no negated constraint.
`n is not Int` and `not n is Int` are compile errors.
To exclude a type, test a predicate in a guard:

```frost
match 'text' {
    v if: not is_int(v) => 'not an Int',
    _ => 'an Int',
}
#= {result: 'not an Int'}
```

A type name is written as the table spells it.
An unknown or lowercase name is a compile error, whose help suggests the right spelling (`int` gives "did you mean `Int`?") or lists the type names.
A colon annotation, `n: Int`, is a compile error whose help reads "test a type with `is`".

`is` works only in a pattern.
Elsewhere, `x is Int` and `not x is Int` are compile errors whose help names the predicate to call instead, such as [`global@is_int`]; each type and type category has one (see [`lang.types`]).
An identity test from other languages, `a is b` or `a is not b`, is a compile error whose help reads "to compare values, use `==` or `!=`".

## Literal patterns

A literal pattern matches a value equal to it by `==` (see [`lang.operators`]).
Every literal form is a pattern:

- Int literals, in any base and with digit separators: `42`, `-7`, `0xff`, `1_000_000`
- Float literals: `1.5`, `-0.0`
- String literals in every form: quoted, raw, and multiline (see [`lang.types.text`])
- Bytes literals: `x'00ff'`
- `null`, `true`, and `false`

```frost
map([0, -1, 255, 1000000], fn n -> match n {
    0 => 'zero',
    -1 => 'minus one',
    0xff => 'hex',
    1_000_000 => 'a million',
})
#= {result: ['zero', 'minus one', 'hex', 'a million']}
```

Because the comparison is `==`, a literal matches only a value of its own type.
`1` does not match `1.0`, `'hi'` does not match the Bytes of the same text, `-0.0` does not match `0.0`, and `false` does not match `null`:

```frost
[
    match 1.0 { 1 => 'Int', 1.0 => 'Float' },
    match x'6869' { 'hi' => 'String', x'6869' => 'Bytes' },
    match -0.0 { 0.0 => 'zero', -0.0 => 'negative zero' },
    match null { false => 'false', null => 'null' },
]
#= {result: ['Float', 'Bytes', 'negative zero', 'null']}
```

A literal never matches an Array or a Map:

```frost
match [1] {
    1 => 'one',
    _ => 'not one',
}
#= {result: 'not one'}
```

A minus sign in a pattern goes only before a number literal.
`-x` and `-(1)` are compile errors ("expected a number after `-`").
A line break may follow the minus sign (see Layout, below).

An Int literal outside the Int range, and a String literal with an invalid escape, are compile errors, as anywhere (see [`lang.types.numbers`] and [`lang.types.text`]).
The least Int, `-9223372036854775808`, is a valid pattern:

```frost
match -9223372036854775808 {
    -9223372036854775808 => 'least',
    _ => 'other',
}
#= {result: 'least'}
```

A literal pattern is a literal alone.
An operator, call, index, or `@` after it is a compile error.
To match the value of an expression, wrap it in parentheses as a value pattern:

```rejected-frost
match 'ab' {
    'a' + 'b' => 'joined',
}
```

```frost
match 'ab' {
    ('a' + 'b') => 'joined',
}
#= {result: 'joined'}
```

A range is not a pattern.
`1..3` is a compile error whose help reads "a pattern cannot be a range; use a guard":

```frost
match 2 {
    n if: n >= 1 and n <= 3 => 'low',
    _ => 'high',
}
#= {result: 'low'}
```

### Format String patterns

A format String pattern (see [`lang.types.text`]) is evaluated when matching reaches it, and matches a value equal to the String it produces.
Its interpolations may read names bound by earlier parts of the same pattern (see Names inside a pattern, below):

```frost
match ['bob', 'hi bob'] {
    [name, $'hi ${name}'] => name,
    _ => 'no greeting',
}
#= {result: 'bob'}
```

## Value patterns

A value pattern is an expression in parentheses, `(expr)`.
It evaluates the expression and matches a value equal to it by `==` (see [`lang.operators`]).
It compares with an existing binding, which a bare name would shadow instead:

```frost
def expected = 'admin'
map(['admin', 'guest'], fn role -> match role {
    (expected) => 'match',
    _ => 'no match',
})
#= {result: ['match', 'no match']}
```

Any expression fits: a call, arithmetic, a structure, or a function.
Arrays and Maps compare deeply, so a Map value pattern matches only a Map with exactly its entries.
Functions compare by identity: a value pattern holding a function matches only that same function.

```frost
def f = fn x -> x
def g = fn x -> x
[
    match 6 { (2 * 3) => 'six', _ => 'other' },
    match {a: 1, b: 2} { ({a: 1}) => 'exact', _ => 'other' },
    match g { (f) => 'f', (g) => 'g' },
]
#= {result: ['six', 'other', 'g']}
```

A value pattern is evaluated only when matching reaches it.
One in an arm not tried, or after a part that did not match, never runs:

```frost
defn note(n) -> {
    print(to_string(n))
    n
}
match [1, 2] {
    [(note(9)), (note(2))] => 'first',
    [(note(1)), (note(2))] => 'second',
}
#= {result: 'second', printed: ['9', '1', '2']}
```

A value pattern may read names bound by earlier parts of the same pattern, but not by later ones (see Names inside a pattern, below):

```frost
map([[2, 2], [2, 3]], fn pair -> match pair {
    [a, (a)] => 'same',
    _ => 'different',
})
#= {result: ['same', 'different']}
```

An error raised while evaluating a value pattern is not a mismatch (see [`lang.errors`]).

Empty parentheses, `()`, are a compile error.
Parentheses never group patterns: they hold an expression, so an alternative cannot go inside them.
Write `1 | 2`, not `(1 | 2)`; `([a] | [b])` is a compile error too.

## Array patterns

An Array pattern, `[p1, p2, ...]`, matches an Array with exactly as many elements as the pattern, each element matching its pattern in order.
`[]` matches the empty Array.
A value that is not an Array, a String or Bytes included, does not match.

```frost
map([[], [1], [1, 2], [1, 2, 3]], fn xs -> match xs {
    [] => 'empty',
    [a] => a,
    [a, b] => a + b,
    _ => 'longer',
})
#= {result: ['empty', 1, 3, 'longer']}
```

A trailing comma is permitted: `[a, b,]` has two elements ([`lang.lexical`]).

To match several values at once, match an Array of them:

```frost
defn classify(a, b) -> match [a, b] {
    [0, 0] => 'origin',
    [0, _] | [_, 0] => 'on an axis',
    _ => 'elsewhere',
}
[classify(0, 0), classify(0, 3), classify(2, 5)]
#= {result: ['origin', 'on an axis', 'elsewhere']}
```

A discarded element, `_`, matches any value, however shaped.

### Rest bindings

A rest binding, `...name`, ends an Array pattern.
It goes only inside one: as an arm's whole pattern or as a branch of an alternative, it is a compile error whose help reads "only Array patterns take a rest binding: `[a, ...rest]`".
The pattern then matches an Array with at least as many elements as come before the rest binding.
The rest binding binds the remaining elements, in order, as a new Array.
It may bind the empty Array:

```frost
[
    match [1, 2, 3, 4] { [a, b, ...rest] => [a, b, rest] },
    match [1] { [a, ...rest] => [a, rest] },
    match [] { [_, ..._] => 'nonempty', _ => 'empty' },
]
#= {result: [[1, 2, [3, 4]], [1, []], 'empty']}
```

`..._` matches the remaining elements without binding them.
`[...all]` matches any Array.

A rest binding:

- comes last, with no trailing comma after it, and at most once per Array pattern;
- follows a comma (`[a, ...rest]`, not `[a ...rest]`);
- is `...` followed by a name or `_` on the same line: `...` alone, `...[a, b]`, and `rest...` are compile errors;
- takes no type constraint.

Each mistake is a compile error.
Most carry help giving the right form, such as "a `...rest` binding comes last, with nothing after it".

When a `def` Array pattern does not match, the error says what it expected:

```frost
def [first, ...rest] = []
[first, rest]
#= {raises: 'expected an Array of at least 1 element'}
```

## Map patterns

A Map pattern, `{key: p, ...}`, matches a Map that holds every key the pattern names, each key's value matching its pattern.
A value that is not a Map does not match.

```frost
match {name: 'Ada', age: 36} {
    {name: n, age: a} => [n, a],
}
#= {result: ['Ada', 36]}
```

A key written as a name is a String: `{name: p}` is the same as `{['name']: p}`.
In an explicit entry, the key is only a key: `{name: n}` binds `n`, not `name`.
The shorthand `{name}` is `{name: name}`: it binds the `'name'` entry's value to the name `name`.
The shorthand takes a type constraint: `{age is Int}` is `{age: age is Int}`.

```frost
def {name, age is Int} = {name: 'Ada', age: 36}
[name, age]
#= {result: ['Ada', 36]}
```

A computed key, `[expr]`, is any expression, evaluated when matching reaches it.
Its value is the key to look up:

```frost
def field = 'id'
def {[field]: value, [1]: one} = {id: 7, [1]: 'first'}
[value, one]
#= {result: [7, 'first']}
```

A computed key may read names bound by earlier parts of the pattern, but not the name its own entry binds, nor a later part's (see Names inside a pattern, below).

A key that is a keyword, a String that is not a name, or a number needs a computed key: `{['if']: x}`, `{['my-key']: x}`, `{[1]: x}`.
A keyword or number written bare as a key is a compile error whose help shows the computed key to write.
So is a quoted key, `{'a': x}` or `{'my-key': x}`; its help shows the name or the computed key to write.
A computed key whose value is not a valid Map key type raises an error ("Type Array is not a valid Map key"; see [`lang.types.collections`] for the key types).

A key finds only an entry of its own key type, by the same equality as `==`.
`[1.0]`, `[true]`, and `['1']` do not find the key `1`:

```frost
def m = {[1]: 'Int key'}
[
    match m { {[1.0]: v} => v, _ => 'no Float key' },
    match m { {[true]: v} => v, _ => 'no Bool key' },
    match m { {['1']: v} => v, _ => 'no String key' },
    match m { {[1]: v} => v, _ => 'no Int key' },
]
#= {result: ['no Float key', 'no Bool key', 'no String key', 'Int key']}
```

### Which Maps match

Every key the pattern names must be present: a missing key does not match.
Keys the pattern does not name are ignored, so `{}` matches any Map.

```frost
map([{name: 'Ada', role: 'admin'}, {role: 'guest'}], fn m -> match m {
    {name} => name,
    _ => 'anonymous',
})
#= {result: ['Ada', 'anonymous']}
```

A key holding `null` is present:

```frost
match {nick: null} {
    {nick} => ['present', nick],
    _ => 'missing',
}
#= {result: ['present', null]}
```

A discarded entry, `{key: _}`, still requires its key.
The shorthand `{_}` names the key `'_'`; it is not a discard.

A pattern may name the same key more than once; each entry matches the same value.

When a `def` Map pattern is missing a key, the error names the key ([`lang.errors`] describes the near-key suggestion):

```frost
def {colour} = {color: 'red'}
colour
#= {raises: ['no value at key "colour"', 'did you mean "color"?']}
```

A Map pattern has no rest binding; it already ignores the keys it does not name.
It has no default values, `{a = 1}`; an optional key binds `null` instead (see Optional Map keys, below).
`def {a = 1} = m` is a compile error whose help reads "Frost patterns have no default values".
An entry is renamed with `key: name`, as in `{a: b}`, never `{a as b}`.

### Optional Map keys

A `?` right after a key makes the entry optional: `{key?}`, `{key? is Type}`, `{key?: p}`, `{[expr]?: p}`.
When the key is absent, the entry matches, and every name its pattern would bind is bound to `null`:

```frost
defn greet(user) -> match user {
    {name, nick?} => [name, nick],
}
[greet({name: 'Ada'}), greet({name: 'Ada', nick: 'A'})]
#= {result: [['Ada', null], ['Ada', 'A']]}
```

This holds at any depth, rest bindings and `as` names included:

```frost
def {pos?: [x, y]} = {}
[x, y]
#= {result: [null, null]}
```

When the key is present, its value must match the entry's pattern, as for any entry, even when the value is `null`:

```frost
map([{}, {n: 1}, {n: 'one'}, {n: null}], fn m -> match m {
    {n? is Int} => n,
    _ => 'not an Int',
})
#= {result: [null, 1, 'not an Int', 'not an Int']}
```

Combined with `or`, an optional key gives a default (see [`lang.operators`]):

```frost
defn port(config) -> match config {
    {port?} => port or 8080,
}
[port({}), port({port: 9000})]
#= {result: [8080, 9000]}
```

An entry binding no name tests the key only when it is present: `{k?: 5}` matches a Map without `k`, or with `k` holding `5`.
(A `def` must bind a name; see [`lang.bindings`].)

When the key is absent, the entry's pattern is not tested, so the value patterns, format Strings, and computed keys inside it are not evaluated.
The optional entry's own computed key is still evaluated, to find out whether the key is present.

An optional entry still requires a Map: a value that is not a Map does not match.

Space before the `?` is permitted.
The `?` goes only right after the key: `{?a}`, `{a: b?}`, and `{a??}` are compile errors whose help reads "an optional key takes `?` right after it".
A computed optional key has no shorthand: `{[k]?}` is a compile error, and `{[k]?: v}` is the form.

Names bound under an optional key are never warned of as unused (see [`lang.errors`]).

## Binding the whole value with `as`

A whole-value binding, `as name` after an Array or Map pattern, binds the whole value, as well as the names the pattern's parts bind:

```frost
def {name} as person = {name: 'Ada', age: 36}
[name, person]
#= {result: ['Ada', {name: 'Ada', age: 36}]}
```

The `as` name gets the value itself, every element or entry included, not only the parts the pattern names.
It is bound only when the Array or Map pattern matches.
`as _` binds nothing.

The Array or Map pattern before `as` may be nested inside another:

```frost
match [[1, 2], 3] {
    [[_, _] as inner, last] => [inner, last],
}
#= {result: [[1, 2], 3]}
```

After a name, `_`, a literal, or any other pattern, `as` is a compile error, whose help reads "`as` binds a whole Array or Map pattern"; a name already binds the whole value.

`as` takes one name: not a pattern, not a type constraint, and not a second `as`.

The `as` name is bound after its pattern's parts, so those parts cannot read it.
A later part of an enclosing pattern can:

```frost
match [{a: 1}, {a: 1}] {
    [{a} as first, (first)] => ['twins', a],
    _ => 'different',
}
#= {result: ['twins', 1]}
```

`as` binds tighter than `|`: in `[a] as xs | [a, _] as xs`, each branch has its own `as`.
To bind the whole value whichever branch matches, write `as` on each branch, as there; parentheses cannot group the alternative (see Value patterns, above).

## Alternatives

An alternative, `p1 | p2 | ...`, matches a value that any of its branches matches.
The branches are tried left to right, and the first that matches is the one that binds.

```frost
map([200, 204, 302, 404], fn code -> match code {
    200 | 201 | 204 => 'success',
    301 | 302 => 'redirect',
    _ => 'other',
})
#= {result: ['success', 'success', 'redirect', 'other']}
```

Alternatives work at any nesting level, as an element or an entry's value:

```frost
match ['HEAD', 304] {
    ['GET' | 'HEAD', 200 | 304] => 'cacheable',
    _ => 'not cacheable',
}
#= {result: 'cacheable'}
```

Every branch must bind the same names, including `as` names and rest bindings, so that the arm can use them whichever branch matched.
The branches may bind them in different positions:

```frost
map([[1, 2], {first: 3}, 'neither'], fn v -> match v {
    [first, ..._] | {first} => first,
    _ => null,
})
#= {result: [1, 3, null]}
```

Branches binding different names are a compile error ("every alternative must bind the same names").
A name under an optional key counts as bound, so `{a?} | {b?}` is a compile error too.

### The first matching branch commits

Once a branch matches, matching moves on with its bindings.
The alternative's later branches are never tried, even if a later part of the pattern then does not match.
That mismatch passes outward: to the next branch of an enclosing alternative, or else to the next arm.

```frost
map([[[1, 2], 2], [[1, 2], 1]], fn v -> match v {
    [[x, _] | [_, x], (x)] => x,
    _ => 'none',
})
#= {result: ['none', 1]}
```

In the first value, `[x, _]` matches and binds `x` to `1`; then `(x)` does not match `2`, and `[_, x]` is not retried.

A branch that does not match binds nothing.
The next branch binds its names afresh, and a later part of the pattern reads whichever branch matched:

```frost
match [3, 5] {
    [x, 2] | [3, x] => x,
}
#= {result: 5}
```

A branch cannot read a name an earlier branch binds: that branch did not match.

An error raised while matching a branch is not a mismatch (see [`lang.errors`]).

A falsy guard does not retry an alternative's other branches either (see Guards, below).

### Unreachable branches

A branch after one that matches every value, such as a name or `_`, can never be tried, and is a compile error ("this alternative branch is never reached").
Put the narrower branch first: `[x] | x`, not `x | [x]`.

### Where `|` may go

`|` is valid only between patterns.
In an expression, including the parentheses of a value pattern, it is a compile error (see [`lang.operators`]).
A trailing `|` with no branch after it is a compile error.
`||` and `or` between patterns are compile errors whose help reads "pattern alternatives are separated by `|`".

## Guards

A guard is a condition on a `match` arm, written `if:` and the condition after the arm's whole pattern.
After the pattern matches, the guard is evaluated, and the arm is taken only when the guard is truthy (see [`lang.expressions`] for truthiness).
When it is falsy, the next arm is tried.

```frost
map([5, 500, -5], fn n -> match n {
    x if: x > 0 and x < 100 => 'small positive',
    x if: x >= 100 => 'large',
    _ => 'non-positive',
})
#= {result: ['small positive', 'large', 'non-positive']}
```

The guard reads the names the pattern binds, its `as` name included, and the names in scope around the `match`.
A guard of an arm whose pattern does not match never runs.

A guard follows whichever branch of an alternative matched.
A falsy guard does not retry the alternative's other branches:

```frost
match [1, 2] {
    [a, _] | [_, a] if: a == 2 => 'second',
    _ => 'next arm',
}
#= {result: 'next arm'}
```

An arm has at most one guard.
To test several conditions, combine them with `and`.
The guard follows the whole pattern, so it cannot go inside a nested pattern or on one branch of an alternative.
A `def` takes no guard ([`lang.bindings`]).

The colon is required, on the same line as `if`.
`if` without a colon, `when`, and `&&` are compile errors whose help reads "a guard is written `if:` before its condition".

An error raised by a guard does not count as falsy (see [`lang.errors`]).

## Matching order

Matching runs in source order, depth first.
An Array or Map pattern first checks that the value is an Array or a Map, and an Array's length, before matching any part.
Then it matches its parts left to right, finishing each nested part before the next.
A Map pattern looks up its keys in the order it lists them.

```frost
defn note(n) -> {
    print(to_string(n))
    n
}
match [1, [2, 3], 4] {
    [(note(1)), [(note(2)), (note(3))], (note(4))] => 'matched',
}
#= {result: 'matched', printed: ['1', '2', '3', '4']}
```

Matching stops at the first part that does not match.
Later parts, with their value patterns, format Strings, and computed keys, are not evaluated:

```frost
defn key(k) -> {
    print(k)
    k
}
match [1] {
    {[key('a')]: x} => x,
    _ => 'not a Map',
}
#= {result: 'not a Map', printed: []}
```

In a `def`, the error says what the first part that does not match expected.

### Names inside a pattern

A pattern's expressions (value patterns, computed keys, and format String interpolations) read the names in scope around the pattern, and the names bound by parts of the pattern already matched.
A name is bound once its part has matched; an `as` name, once its whole Array or Map pattern has matched.
So an expression cannot read a name bound by a later part, by its own entry, or by the `as` that encloses it.
Where the scope around the pattern holds a binding of that name, the expression reads that binding:

```frost
def label = 'k'
def result = do {
    def {[label]: label} = {k: 1}
    label
}
[result, label]
#= {result: [1, 'k']}
```

Otherwise the name is not defined, which is a compile error:

```rejected-frost
def [(xs)] as xs = [1]
```

Within an alternative, a branch reads the names bound before the alternative and those its own earlier parts bind, never those of an earlier branch.

## Layout

Inside the brackets of an Array or Map pattern, and inside a `match`'s braces, line breaks are insignificant.
A pattern may break around `|`, `is`, and `as`, after a negative literal's `-`, and between elements and entries:

```frost
match {kind: 'b', size: 2} {
    {
        kind: 'a'
            | 'b',
        size,
    } as item
        if: size > 1
        => item.kind,
    _ => 'other',
}
#= {result: 'b'}
```

Outside brackets, a `def` pattern ends at a line break, as a statement does (see [`lang.lexical`]).

A few line breaks are errors even inside brackets ([`lang.lexical`]).

## Forms from other languages

Each of these forms is a compile error.
Most carry help naming the Frost form:

| Written | Frost form |
|---|---|
| `let y => ...`, `def y = 1 => ...` | a bare name: `y => ...` |
| `n is Int or Float`, `n is Int \| Float` | `n is Int \| n is Float` |
| `n is not Int` | a guard: `n if: not is_int(n)` |
| `n: Int` | `n is Int` |
| `1 \|\| 2`, `1 or 2` | `1 \| 2` |
| `1..3`, `1..=3`, `'a'..'z'` | a guard: `n if: n >= 1 and n <= 3` |
| `[a, *rest]`, `[a, ..rest]`, `[a, rest...]` | `[a, ...rest]` |
| `{a, ...rest}` | `{a}`: a Map pattern ignores keys it does not name |
| `{a = 1}`, `[a = 1]` | no default values; `{a?}`, then `a or 1` |
| `{a as b}` | `{a: b}` |
| `{'a': v}`, `{1: v}`, `{if: v}` | `{a: v}`, `{[1]: v}`, `{['if']: v}` |
| `n when n > 0`, `n if n > 0`, `n && n > 0` | `n if: n > 0` |
