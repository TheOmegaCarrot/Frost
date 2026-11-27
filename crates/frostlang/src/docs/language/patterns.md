# Patterns

A pattern describes the shape a value must have, and names the parts of it to bind.
`match` arms and `def` statements use the same patterns, described here.

## Where patterns appear

Patterns appear in two places:

- in each arm of a `match` expression, before the `=>` (see [`lang.expressions`]);
- in a `def` statement, before the `=` (see [`lang.bindings`]), including `export def` (see [`lang.modules`]).

A pattern matches the same values and binds the same names in both places:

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

The difference is what happens when the value does not match.
In a `match`, the next arm is tried.
A `def` raises an error (see [`lang.errors`]):

```frost
def [a, b] = [1, 2, 3]
a + b
#= {raises: 'does not match'}
```

A lambda's parameters are plain names, not patterns (see [`lang.functions`]).

## Pattern forms

| Form | Example | Matches | Binds |
|---|---|---|---|
| Name | `x` | any value | the value to `x` |
| Discard | `_` | any value | nothing |
| Type constraint | `n is Int`, `_ is Numeric` | a value of that type, or of a type in that [type category](frost:lang.types) | the value to `n`, or nothing |
| Literal | `42`, `-1.5`, `'hi'`, `x'00ff'`, `true`, `null` | a value equal to the literal | nothing |
| Format String | `$'id-${n}'` | a String equal to the formatted String | nothing |
| Value pattern | `(limit)`, `(a + 1)` | a value equal to the expression's value | nothing |
| Array pattern | `[a, b]`, `[]` | an Array of exactly that many elements, each matching | the names its elements bind |
| Rest binding | `[a, ...others]` | an Array with at least as many elements as come before the rest binding | the remaining elements, as an Array |
| Map pattern | `{name, age: a}`, `{[k]: v}` | a Map holding every key named, each value matching | the names its entries bind |
| Optional Map key | `{nick?}`, `{port?: p}` | a Map, with or without that key | the value, or `null` when the key is absent |
| Whole-value binding | `[a, b] as pair`, `{name} as person` | what the Array or Map pattern matches | the whole value too |
| Alternative | `1 \| 2 \| 3`, `[x] \| {x}` | a value any branch matches | the matching branch's names |

Array and Map patterns contain patterns, so every form can be nested inside them, to any depth:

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

Nothing else is a pattern.
An expression such as `a + 1`, `not x`, or a lambda is rejected as a pattern.
To compare the value with an expression's value, put the expression in parentheses: that makes it a value pattern.

## Names and the discard

A name matches any value and binds it:

```frost
match [1, 2] {
    pair => pair,
}
#= {result: [1, 2]}
```

No keyword comes before the name: write `pair`, not `let pair` or `def pair`.

The discard, `_`, matches any value and binds nothing.
It may appear any number of times in one pattern:

```frost
def [_, second, _] = ['a', 'b', 'c']
second
#= {result: 'b'}
```

`_` is not a name, so it cannot be read afterward (see [`lang.lexical`]).

A bare name in a pattern always binds a new name.
It never compares the value with an existing binding of the same name.
To compare with an existing binding, write a value pattern, `(name)`.
Below, the bare name `expected` binds `'guest'`, while the value pattern `(expected)` compares `'guest'` with `'admin'`:

```frost
def expected = 'admin'

[
    match 'guest' { expected => ['bound', expected] },
    match 'guest' { (expected) => 'equal', _ => 'not equal' },
]
#= {result: [['bound', 'guest'], 'not equal']}
```

Whether a pattern may shadow a name that is already bound is covered in [`lang.bindings`].

A type name alone in a pattern, such as `String`, is also a name (see [`lang.lexical`]).
It binds the value and tests nothing.
To test the type, write a type constraint, such as `v is String`.

A pattern binds each name at most once, counting nested parts, the rest binding, and the `as` name.
Repeating a name is rejected.
It does not test that the two parts are equal.
For example, this is rejected:

```rejected-frost
match [1, [2]] {
    [a, [a]] => a,
}
```

To require two parts to be equal, write the second one as a value pattern, `(a)`:

```frost
[[1, [1]], [1, [2]]] @ map(fn v -> match v {
    [a, [(a)]] => 'same',
    _ => 'different',
})
#= {result: ['same', 'different']}
```

The abbreviated lambda placeholders (`$`, `$1` to `$9`, `$$`) cannot be bound in a pattern (see [`lang.functions`]).

## Type constraints

A type constraint is a name or `_`, then `is`, then a type name or type category name.
It matches a value of that type, or of a type in that category.
It binds the value unchanged:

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

In a `def`, a value of another type does not match, so the `def` raises an error:

```frost
def s is String = 5
s
#= {raises: 'a String'}
```

Each type name, `Null`, `Bool`, `Int`, `Float`, `String`, `Bytes`, `Array`, `Map`, `Function`, or `Opaque`, matches a value of that type (see [`lang.types`]).
So `Null` matches only `null`, and `Function` matches any function.

Each type category name, `Primitive`, `Numeric`, `Structured`, `Flat`, or `Nonnull`, matches a value of any type in that category.
[`lang.types`] lists the types in each category.

A type constraint tests the type, not [truthiness](frost:lang.expressions).
So `Nonnull` matches `false`, even though `false` is falsy:

```frost
[null, false, 0, 1.5, 'a'] @ map(fn v -> match v {
    _ is Nonnull => 'nonnull',
    _ => 'null',
})
#= {result: ['null', 'nonnull', 'nonnull', 'nonnull', 'nonnull']}
```

A type constraint can follow a name or `_` anywhere in a pattern: as the whole pattern, as an element, as an entry's value, or in a Map shorthand such as `{n is Int}` (see Map patterns, below):

```frost
match {id: 7, tags: ['a']} {
    {id is Int, tags: [first is String, ..._]} => [id, first],
}
#= {result: [7, 'a']}
```

A type constraint cannot follow anything else: an Array or Map pattern, a literal, a value pattern, a rest binding, or an `as` name.
An Array or Map pattern already tests the type, so a type constraint after it would add nothing.
To name the whole value as well as its parts, write `as` instead: `[a, b] as pair` (see Binding the whole value with `as`, below).

A pattern takes only one type constraint, so `n is Int is Float` is rejected.
To match several types, write an alternative with a type constraint on each branch:

```frost
match 2.5 {
    n is Int | n is Float => n * 2,
    _ => 'not a number',
}
#= {result: 5.0}
```

`n is Int | Float` does not work.
Its second branch, `Float`, is a name, so the two branches bind different names, and the pattern is rejected.
`n is Int or Float` is rejected too.

There is no negated type constraint: `n is not Int` and `not n is Int` are rejected.
To exclude a type, call a predicate in a guard (see Guards, below):

```frost
match 'text' {
    v if: not is_int(v) => 'not an Int',
    _ => 'an Int',
}
#= {result: 'not an Int'}
```

Type names and type category names are written exactly as above, with a capital letter.
A lowercase or unknown name, such as `int`, is rejected.
A type is never written after a colon: write `n is Int`, not `n: Int`.

`is` works only in patterns.
In other expressions, `x is Int` is rejected; call the matching predicate instead, such as [`global@is_int`].
Each type and type category has one (see [`lang.types`]).
`is` is not an identity test either: to compare two values, use `==` or `!=` (see [`lang.operators`]).

## Literal patterns

A literal pattern matches a value equal to it by `==` (see [`lang.operators`]).
Every kind of literal can be a pattern:

- Int literals, in any base and with digit separators: `42`, `-7`, `0xff`, `1_000_000`
- Float literals: `1.5`, `-0.0`
- String literals in every form: quoted, raw, and multiline (see [`lang.types.text`])
- Bytes literals: `x'00ff'`
- `null`, `true`, and `false`

This example matches Int literals written in several forms:

```frost
[0, -1, 255, 1000000] @ map(fn n -> match n {
    0 => 'zero',
    -1 => 'minus one',
    0xff => 'hex',
    1_000_000 => 'a million',
})
#= {result: ['zero', 'minus one', 'hex', 'a million']}
```

Because the comparison is `==`, a literal matches only a value of its own type.
`1` does not match `1.0`.
`'hi'` does not match Bytes with the same text.
`-0.0` does not match `0.0`.
`false` does not match `null`.
Each line below shows one of these cases:

```frost
[
    match 1.0 { 1 => 'Int', 1.0 => 'Float' },
    match x'6869' { 'hi' => 'String', x'6869' => 'Bytes' },
    match -0.0 { 0.0 => 'zero', -0.0 => 'negative zero' },
    match null { false => 'false', null => 'null' },
]
#= {result: ['Float', 'Bytes', 'negative zero', 'null']}
```

For the same reason, a literal never matches an Array or a Map.

A literal pattern is the literal alone.
Anything after it, such as an operator, a call, field access, or `@`, is rejected: `'a' + 'b'` is not a pattern.
To match the value of an expression, put the expression in parentheses, as a value pattern:

```frost
match 'ab' {
    ('a' + 'b') => 'joined',
}
#= {result: 'joined'}
```

In a pattern, a minus sign can only come before a number literal.
`-x` and `-(1)` are rejected; write a value pattern such as `(-x)` instead.

A range such as `1..3` is not a pattern.
Use a guard instead (see Guards, below):

```frost
match 2 {
    n if: n >= 1 and n <= 3 => 'low',
    _ => 'high',
}
#= {result: 'low'}
```

An Int literal outside the Int range, or a String literal with an invalid escape, is rejected here as anywhere else (see [`lang.types.numbers`] and [`lang.types.text`]).
The least Int, `-9223372036854775808`, is a valid pattern, even though its digits alone are out of range: the minus sign and the digits are read as one negative literal (see [`lang.types.numbers`]).

### Format String patterns

A format String pattern (see [`lang.types.text`]) matches a String equal to the String it produces.
It is evaluated when matching reaches it.
Its interpolations can read names bound by earlier parts of the same pattern (see Names inside a pattern, below):

```frost
match ['bob', 'hi bob'] {
    [name, $'hi ${name}'] => name,
    _ => 'no greeting',
}
#= {result: 'bob'}
```

A format String pattern does not extract parts of the String.
`$'id-${n}'` reads an `n` that is already bound; it does not bind `n`.

## Value patterns

A value pattern is an expression in parentheses, `(expr)`.
It evaluates the expression, and matches a value equal to the result by `==` (see [`lang.operators`]).
Its most common use is to compare the value with an existing binding, where a bare name would bind a new name instead (see Names and the discard, above).

The expression can be anything: a call, arithmetic, an Array or Map, or a function.
Arrays and Maps compare deeply, so a Map value pattern matches only a Map with exactly the same entries.
Functions compare by identity, so a value pattern holding a function matches only that same function.
Below, the first match uses arithmetic, the second a Map, and the third functions:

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
If its arm is not tried, or an earlier part did not match, it never runs:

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

The first arm stops at `note(9)`, which does not match `1`, so its `note(2)` is never called.

A value pattern can read names bound by earlier parts of the same pattern, but not by later ones.
For example, in `[a, [(a)]]` (see Names and the discard, above), `(a)` reads the `a` bound by the first element.
Names inside a pattern, below, gives the full rule.

If evaluating a value pattern raises an error, matching stops: no other branch or arm is tried, and the error is raised from the `match` or `def` (see [`lang.errors`]).

Empty parentheses, `()`, are rejected.
Parentheses never group patterns, because they always hold an expression.
So an alternative cannot go inside them: write `1 | 2`, not `(1 | 2)`.
`([a] | [b])` is rejected too.

## Array patterns

An Array pattern, `[p1, p2, ...]`, matches an Array with exactly as many elements as the pattern.
Each element must match the pattern in the same position.
`[]` matches the empty Array.
A value that is not an Array does not match, even a String or Bytes.

```frost
[[], [1], [1, 2], [1, 2, 3]] @ map(fn xs -> match xs {
    [] => 'empty',
    [a] => a,
    [a, b] => a + b,
    _ => 'longer',
})
#= {result: ['empty', 1, 3, 'longer']}
```

A trailing comma is allowed: `[a, b,]` has two elements (see [`lang.lexical`]).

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

### Rest bindings

A rest binding, `...name`, at the end of an Array pattern matches all the remaining elements.
Any name works, such as `...rest`, `...others`, or `...more`.
The pattern then matches an Array with at least as many elements as come before the rest binding.
The rest binding binds the remaining elements, in order, as a new Array.
That Array may be empty, as in the second match below:

```frost
[
    match [1, 2, 3, 4] { [a, b, ...others] => [a, b, others] },
    match [1] { [a, ...more] => [a, more] },
    match [] { [_, ..._] => 'nonempty', _ => 'empty' },
]
#= {result: [[1, 2, [3, 4]], [1, []], 'empty']}
```

`..._` matches the remaining elements without binding them.
`[...all]` matches any Array.

A rest binding:

- comes last in its Array pattern, with no comma after it;
- appears at most once in an Array pattern;
- follows a comma: `[a, ...rest]`, not `[a ...rest]`;
- is `...` followed by a name or `_`, on the same line;
- takes no type constraint.

Other spellings, such as `*rest`, `..rest`, `rest...`, `...` alone, or `...[a, b]`, are rejected.
A rest binding is allowed only inside an Array pattern: it cannot be a whole pattern, or a branch of an alternative.

## Map patterns

A Map pattern, `{key: p, ...}`, matches a Map that holds every key the pattern names, where each key's value matches its pattern.
A value that is not a Map does not match.

```frost
match {name: 'Ada', age: 36} {
    {name: n, age: a} => [n, a],
}
#= {result: ['Ada', 36]}
```

A key written as a name is a String: `{name: p}` means `{['name']: p}`.
In an entry such as `{name: n}`, the key is only a key: it binds `n`, not `name`.
The shorthand `{name}` means `{name: name}`: it binds the value at key `'name'` to the name `name`.
The shorthand can take a type constraint: `{age is Int}` means `{age: age is Int}`.

```frost
def {name, age is Int} = {name: 'Ada', age: 36}
[name, age]
#= {result: ['Ada', 36]}
```

In a computed key, `[expr]`, the expression can be anything.
Its value is the key to look up.
It is evaluated when matching reaches it.
Here, one computed key reads a binding, and the other is an Int:

```frost
def field = 'id'

def {[field]: value, [1]: one} = {id: 7, [1]: 'first'}
[value, one]
#= {result: [7, 'first']}
```

A computed key can read names bound by earlier parts of the pattern.
It cannot read the name its own entry binds, or names bound by later parts (see Names inside a pattern, below).

Use a computed key for a key that is a keyword, a String that is not a name, or a number: `{['if']: x}`, `{['my-key']: x}`, `{[1]: x}`.
Writing such a key bare is rejected.
So is a quoted key, such as `{'a': x}` or `{'my-key': x}`: write `{a: x}` or `{['my-key']: x}` instead.
If a computed key's value is of a type that cannot be a Map key, such as an Array, matching raises an error (see [`lang.types.collections`] for the key types).

Keys are compared with `==`, so a key finds only an entry whose key has the same type and value.
So `[1.0]`, `[true]`, and `['1']` do not find the key `1`:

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

Every key the pattern names must be present.
A missing key does not match.
Keys the pattern does not name are ignored, so `{}` matches any Map.

```frost
[{name: 'Ada', role: 'admin'}, {role: 'guest'}] @ map(fn m -> match m {
    {name} => name,
    _ => 'anonymous',
})
#= {result: ['Ada', 'anonymous']}
```

A key whose value is `null` is present:

```frost
match {nick: null} {
    {nick} => ['present', nick],
    _ => 'missing',
}
#= {result: ['present', null]}
```

A discarded entry, `{key: _}`, still requires its key.
The shorthand `{_}` is not a discard: it names the key `'_'`.

A pattern may name the same key more than once.
Each entry then matches against the same value.
This lets one entry take the value apart while another binds it whole:

```frost
match {pos: [3, 4]} {
    {pos: [x, _], pos: p} => [x, p],
}
#= {result: [3, [3, 4]]}
```

A Map pattern has no rest binding, because it already ignores the keys it does not name: write `{a}`, not `{a, ...rest}`.
Patterns have no default values, such as `{a = 1}` or `[a = 1]`.
Use an optional key instead, which binds `null` when the key is absent (see Optional Map keys, below).
To bind an entry's value to a different name, write `{a: b}`, not `{a as b}`.

### Optional Map keys

A `?` after a key makes the entry optional: `{key?}`, `{key? is Type}`, `{key?: p}`, `{[expr]?: p}`.
When the key is absent, the entry still matches, and every name its pattern would bind is bound to `null`:

```frost
defn greet(user) -> match user {
    {name, nick?} => [name, nick],
}

[greet({name: 'Ada'}), greet({name: 'Ada', nick: 'A'})]
#= {result: [['Ada', null], ['Ada', 'A']]}
```

That includes names nested at any depth, rest bindings, and `as` names:

```frost
def {pos?: [x, ...more] as p} = {}
[x, more, p]
#= {result: [null, null, null]}
```

When the key is present, its value must match the entry's pattern, as for any entry.
This is true even when the value is `null`:

```frost
[{}, {n: 1}, {n: 'one'}, {n: null}] @ map(fn m -> match m {
    {n? is Int} => n,
    _ => 'not an Int',
})
#= {result: [null, 1, 'not an Int', 'not an Int']}
```

Together with `or`, an optional key gives a default value (see [`lang.operators`]):

```frost
defn port(config) -> match config {
    {port?} => port or 8080,
}

[port({}), port({port: 9000})]
#= {result: [8080, 9000]}
```

An entry that binds no name tests the key only when it is present.
For example, `{k?: 5}` matches a Map without `k`, or a Map where `k` holds `5`.
On its own, `{k?: 5}` binds no name, so it cannot be the pattern of a `def` (see [`lang.bindings`]).

When the key is absent, the entry's pattern is not tested.
The value patterns, format Strings, and computed keys inside it are not evaluated.
The optional entry's own computed key is still evaluated, to find out whether the key is present.

An optional entry still needs a Map: a value that is not a Map does not match.

The `?` goes after the key and nowhere else: `{?a}`, `{a: b?}`, and `{a??}` are rejected.
A computed optional key has no shorthand: write `{[k]?: v}`, not `{[k]?}`.

Frost's warning about unused names (see [`lang.errors`]) skips names bound under an optional key.

## Binding the whole value with `as`

A whole-value binding, `as name` after an Array or Map pattern, binds the whole value to that name.
The names that the pattern's parts bind are bound too:

```frost
def {name} as person = {name: 'Ada', age: 36}
[name, person]
#= {result: ['Ada', {name: 'Ada', age: 36}]}
```

The `as` name gets the whole value, with all its elements or entries, not only the parts the pattern names.
It is bound only when the Array or Map pattern matches.
`as _` binds nothing.

The Array or Map pattern before `as` may be nested inside another pattern:

```frost
match [[1, 2], 3] {
    [[_, _] as inner, last] => [inner, last],
}
#= {result: [[1, 2], 3]}
```

The `as` name is bound after the parts of its own pattern, so those parts cannot read it.
A later part of an enclosing pattern can:

```frost
match [{a: 1}, {a: 1}] {
    [{a} as first, (first)] => ['twins', a],
    _ => 'different',
}
#= {result: ['twins', 1]}
```

`as` binds more tightly than `|`.
In `[a] as xs | [a, _] as xs`, each branch has its own `as`.
To bind the whole value whichever branch matches, write `as` on each branch, as in that example.
Parentheses cannot group an alternative (see Value patterns, above).

`as` can only follow an Array or Map pattern.
After a name, `_`, a literal, or any other pattern, it is rejected; a name already binds the whole value.
`as` takes a single name: not a pattern, not a type constraint, and not a second `as`.

## Alternatives

An alternative, `p1 | p2 | ...`, matches a value that any of its branches matches.
The branches are tried from left to right.
The first branch that matches is the one that binds:

```frost
[200, 204, 302, 404] @ map(fn code -> match code {
    200 | 201 | 204 => 'success',
    301 | 302 => 'redirect',
    _ => 'other',
})
#= {result: ['success', 'success', 'redirect', 'other']}
```

Alternatives can appear at any depth, for example as an element or as an entry's value:

```frost
match ['HEAD', 304] {
    ['GET' | 'HEAD', 200 | 304] => 'cacheable',
    _ => 'not cacheable',
}
#= {result: 'cacheable'}
```

Every branch must bind the same names, including `as` names and rest bindings.
That way, the arm can use them whichever branch matched.
The branches may bind the names in different positions:

```frost
[[1, 2], {first: 3}, 'neither'] @ map(fn v -> match v {
    [first, ..._] | {first} => first,
    _ => null,
})
#= {result: [1, 3, null]}
```

Branches that bind different names are rejected.
A name under an optional key counts as bound, so `{a?} | {b?}` is rejected too.

### The first matching branch wins

Once a branch matches, matching continues with that branch's bindings.
The later branches are never tried, even if a later part of the pattern then does not match.
That mismatch passes outward: to the next branch of an enclosing alternative, if there is one, or else to the next arm.

```frost
[[[1, 2], 2], [[1, 2], 1]] @ map(fn v -> match v {
    [[x, _] | [_, x], (x)] => x,
    _ => 'none',
})
#= {result: ['none', 1]}
```

In the first value, `[x, _]` matches and binds `x` to `1`.
Then `(x)` does not match `2`, and `[_, x]` is not tried.

A branch that does not match binds nothing.
The next branch binds its names fresh.
Later parts of the pattern read the names from whichever branch matched:

```frost
match [3, 5] {
    [x, 2] | [3, x] => x,
}
#= {result: 5}
```

For the names a branch can read, see Names inside a pattern, below.

If matching a branch raises an error, matching stops: no other branch or arm is tried (see [`lang.errors`]).

A falsy guard does not retry the other branches either (see Guards, below).

### Unreachable branches

A branch that comes after one that matches every value, such as a name or `_`, can never be tried.
Such a branch is rejected.
Put the narrower branch first: `[x] | x`, not `x | [x]`.

### Where `|` may go

`|` is valid only between patterns.
In an expression, including inside the parentheses of a value pattern, it is rejected (see [`lang.operators`]).
A trailing `|` is rejected.
Separate branches with `|`, not `||` or `or`.

## Guards

A guard is a condition on a `match` arm.
It is written after the arm's whole pattern, as `if:` followed by the condition.
After the pattern matches, the guard is evaluated.
The arm is taken only if the guard is truthy (see [`lang.expressions`] for truthiness).
If the guard is falsy, the next arm is tried.

```frost
[5, 500, -5] @ map(fn n -> match n {
    x if: x > 0 and x < 100 => 'small positive',
    x if: x >= 100 => 'large',
    _ => 'non-positive',
})
#= {result: ['small positive', 'large', 'non-positive']}
```

The guard can read the names the pattern binds, including its `as` name, and the names in scope around the `match`.
If the pattern does not match, the guard never runs.

A guard applies to whichever branch of an alternative matched.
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
The guard follows the whole pattern, so it cannot go inside a nested pattern or on a single branch of an alternative.
A `def` takes no guard (see [`lang.bindings`]).

The colon is required, and it must be on the same line as `if`.
The condition may start on the next line.
A guard always starts with `if:`.
`if` without the colon is rejected, and so are `when` and `&&` in place of `if:`.

If a guard raises an error, matching stops: the next arm is not tried (see [`lang.errors`]).

## Matching order

Matching runs in source order, depth first.
An Array or Map pattern first checks the value's type, and an Array's length, before it matches any part.
Then it matches its parts from left to right.
Each nested part finishes before the next part starts.
A Map pattern looks up its keys in the order the pattern lists them.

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
Later parts are not evaluated, including their value patterns, format Strings, and computed keys:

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

`[1]` is not a Map, so the pattern does not match, and its computed key is never evaluated.

### Names inside a pattern

A pattern's expressions are its value patterns, computed keys, and format String interpolations.
They can read the names in scope around the pattern.
They can also read names bound by parts of the pattern that have already matched.
A name is bound once its part has matched.
An `as` name is bound once its whole Array or Map pattern has matched.
So an expression cannot read a name bound by a later part, by its own entry, or by the `as` around it.
If the scope around the pattern has a binding with that name, the expression reads that binding.
In this example, a [`do` block](frost:lang.expressions) gives the inner `def` its own scope:

```frost
def label = 'k'

def result = do {
    def {[label]: label} = {k: 1}
    label
}

[result, label]
#= {result: [1, 'k']}
```

The computed key `[label]` reads the outer `label`, `'k'`.
The entry then binds a new `label` to `1`, inside the block.

Otherwise the name is not defined, and the script is rejected.
For example, in `def [(xs)] as xs = [1]`, the value pattern `(xs)` cannot read `xs`.

Within an alternative, a branch reads the names bound before the alternative, and the names its own earlier parts bind.
It never reads names from an earlier branch.

## Layout

Inside the brackets of an Array or Map pattern, and inside a `match`'s braces, a pattern may span lines freely.
Line breaks may appear between elements and entries, around `|`, `is`, and `as`, and after a negative literal's `-`.
For example:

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

A few line breaks are not allowed, even inside brackets: before a `:` (see [`lang.lexical`]), before an optional key's `?`, and between `...` and the rest binding's name.
Spaces, though, may appear on either side of an optional key's `?`.

Outside brackets, a `def` pattern ends at the end of the line, as any statement does (see [`lang.lexical`]).
