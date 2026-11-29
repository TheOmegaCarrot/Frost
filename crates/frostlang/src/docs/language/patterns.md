# Patterns

A pattern describes the shape a value must have, and names the parts of it to bind.
`match` arms and `def` statements use the same patterns, described here.

## Where patterns appear

Patterns appear in two places:

- in each arm of a `match` expression, before the `=>` (see [`lang.expressions`]);
- in a `def` statement, before the `=` (see [`lang.bindings`]), including `export def` (see [`lang.modules`]).

A pattern matches the same values and binds the same names in both places.
The difference is what happens when the value does not match.
In a `match`, the next arm is tried.
A `def` raises an error (see [`lang.errors`]):

```frost
def [a, b] = [1, 2, 3]
a + b
#= {raises: 'does not match'}
```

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

Any other expression, such as `a + 1` or a call, is rejected as a pattern.
To compare the value with an expression's value, put the expression in parentheses: that makes it a value pattern.

## Names and the discard

A name matches any value and binds it.
The discard, `_`, matches any value and binds nothing.
It may appear any number of times in one pattern.

A bare name in a pattern always binds a new name, even when a binding of that name already exists.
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

A pattern binds each name at most once, counting nested parts, the rest binding, and the `as` name.
Repeating a name is rejected; it does not test that the two parts are equal:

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

## Type constraints

A type constraint is a name or `_`, then `is`, then a type name or type category name (see [`lang.types`]).
It matches a value of that type, or of a type in that category, and binds the value unchanged:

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

A type constraint can follow a name or `_` anywhere in a pattern, including in a Map shorthand such as `{n is Int}` (see Map patterns, below):

```frost
match {id: 7, tags: ['a']} {
    {id is Int, tags: [first is String, ..._]} => [id, first],
}
#= {result: [7, 'a']}
```

It cannot follow anything else: an Array or Map pattern, a literal, a value pattern, a rest binding, or an `as` name.
To name a whole Array or Map as well as its parts, write `as` instead: `[a, b] as pair` (see Binding the whole value with `as`, below).

A pattern takes only one type constraint.
To match several types, write an alternative with a type constraint on each branch:

```frost
match 2.5 {
    n is Int | n is Float => n * 2,
    _ => 'not a number',
}
#= {result: 5.0}
```

`n is Int | Float` is rejected: its second branch, `Float`, is a name, so the two branches bind different names.

To exclude a type, call a predicate in a guard (see Guards, below):

```frost
match 'text' {
    v if: not is_int(v) => 'not an Int',
    _ => 'an Int',
}
#= {result: 'not an Int'}
```

## Literal patterns

A literal pattern matches a value equal to it by `==` (see [`lang.operators`]).
Every kind of literal can be a pattern, in any of the forms it can be written in: Int, Float, String (see [`lang.types.text`]), and Bytes literals, `null`, `true`, and `false`.
A minus sign may come only before a number literal, as in `-1`; for `-x`, write a value pattern, `(-x)`.

Because the comparison is `==`, `1` does not match `1.0`, `'hi'` does not match Bytes with the same text, and `-0.0` does not match `0.0`:

```frost
[
    match 1.0 { 1 => 'Int', 1.0 => 'Float' },
    match x'6869' { 'hi' => 'String', x'6869' => 'Bytes' },
    match -0.0 { 0.0 => 'zero', -0.0 => 'negative zero' },
]
#= {result: ['Float', 'Bytes', 'negative zero']}
```

### Format String patterns

A format String pattern (see [`lang.types.text`]) matches a String equal to the String it produces.
Its interpolations can read names bound by earlier parts of the same pattern (see Names inside a pattern, below):

```frost
match ['bob', 'hi bob'] {
    [name, $'hi ${name}'] => name,
    _ => 'no greeting',
}
#= {result: 'bob'}
```

A format String pattern only compares: `$'id-${n}'` reads an `n` that is already bound, and does not bind `n`.

## Value patterns

A value pattern is an expression in parentheses, `(expr)`, such as a binding, a call, or arithmetic.
It matches a value equal to the expression's value by `==` (see [`lang.operators`]).
So a Map value pattern matches only a Map with exactly the same entries, while a Map pattern ignores keys it does not name:

```frost
def m = {a: 1, b: 2}

[
    match m { ({a: 1}) => 'equal', _ => 'not equal' },
    match m { {a: 1} => 'has a: 1', _ => 'no a: 1' },
]
#= {result: ['not equal', 'has a: 1']}
```

Parentheses always hold an expression, so they cannot group patterns: write `1 | 2`, not `(1 | 2)`.

## Array patterns

An Array pattern, `[p1, p2, ...]`, matches an Array with exactly as many elements as the pattern, each matching the pattern in the same position.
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
Any name works, such as `...rest`, `...others`, or `...more`, and `..._` binds nothing.
The pattern then matches an Array with at least as many elements as come before the rest binding.
The rest binding binds the remaining elements, in order, as a new Array, which may be empty:

```frost
[
    match [1, 2, 3, 4] { [a, b, ...others] => [a, b, others] },
    match [1] { [a, ...more] => [a, more] },
    match [] { [_, ..._] => 'nonempty', _ => 'empty' },
]
#= {result: [[1, 2, [3, 4]], [1, []], 'empty']}
```

A rest binding is allowed only inside an Array pattern.
It comes last, appears at most once, and takes no type constraint.

## Map patterns

A Map pattern, `{key: p, ...}`, matches a Map that holds every key the pattern names, where each key's value matches its pattern.
A missing key does not match.
A value that is not a Map does not match.

```frost
match {name: 'Ada', age: 36} {
    {name: n, age: a} => [n, a],
}
#= {result: ['Ada', 36]}
```

Keys are written as in a Map literal (see [`lang.types.collections`]).
A key written as a name is a String: `{name: n}` means `{['name']: n}`, and binds `n`, not `name`.
The shorthand `{name}` means `{name: name}`, and `{age is Int}` means `{age: age is Int}`:

```frost
def {name, age is Int} = {name: 'Ada', age: 36}
[name, age]
#= {result: ['Ada', 36]}
```

A computed key, `[expr]`, looks up the expression's value, which may be of any key type.
Here, one computed key reads a binding, and the other is an Int:

```frost
def field = 'id'

def {[field]: value, [1]: one} = {id: 7, [1]: 'first'}
[value, one]
#= {result: [7, 'first']}
```

A key finds only an entry whose key is equal to it by `==`, so `{[1.0]: v}` does not find the key `1`.
If a computed key's value is of a type that cannot be a Map key, such as an Array, matching raises an error.

### Which Maps match

Keys the pattern does not name are ignored, so `{}` matches any Map.
A key whose value is `null` is present:

```frost
match {nick: null} {
    {nick} => ['present', nick],
    _ => 'missing',
}
#= {result: ['present', null]}
```

A discarded entry, `{key: _}`, still requires its key.
The shorthand `{_}` is not a discard: it requires the key `'_'`.

A pattern may name the same key more than once.
Each entry then matches against the same value.
This lets one entry take the value apart while another binds it whole:

```frost
match {pos: [3, 4]} {
    {pos: [x, _], pos: p} => [x, p],
}
#= {result: [3, [3, 4]]}
```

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
When the key is absent, the value patterns, format Strings, and computed keys inside the entry's pattern are not evaluated.
The entry's own computed key, as in `{[k]?: v}`, is still evaluated, to find out whether the key is present.

## Binding the whole value with `as`

A whole-value binding, `as name` after an Array or Map pattern, binds the whole value to that name, with all its elements or entries, not only the parts the pattern names.
The names that the pattern's parts bind are bound too:

```frost
def {name} as person = {name: 'Ada', age: 36}
[name, person]
#= {result: ['Ada', {name: 'Ada', age: 36}]}
```

`as` takes a single name.
After any pattern other than an Array or Map pattern, such as a name or a literal, `as` is rejected; a name already binds the whole value.

`as` binds more tightly than `|`.
In `[a] as xs | [a, _] as xs`, each branch has its own `as`.
To bind the whole value whichever branch matches, write `as` on each branch, as in that example.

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

Every branch must bind the same names, including `as` names and rest bindings, so the arm can use them whichever branch matched.
The branches may bind the names in different positions:

```frost
[[1, 2], {first: 3}, 'neither'] @ map(fn v -> match v {
    [first, ..._] | {first} => first,
    _ => null,
})
#= {result: [1, 3, null]}
```

A name under an optional key counts as bound, so `{a?} | {b?}` is rejected.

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

### Unreachable branches

A branch that comes after one that matches every value, such as a name or `_`, can never be tried.
Such a branch is rejected.
Put the narrower branch first: `[x] | x`, not `x | [x]`.

## Guards

A guard is a condition on a `match` arm, written after the arm's whole pattern as `if:` followed by the condition.
After the pattern matches, the guard is evaluated.
The arm is taken only if the guard is truthy (see [`lang.expressions`] for truthiness); otherwise the next arm is tried.
The guard can read the names the pattern binds, including its `as` name.

```frost
[5, 500, -5] @ map(fn n -> match n {
    x if: x > 0 and x < 100 => 'small positive',
    x if: x >= 100 => 'large',
    _ => 'non-positive',
})
#= {result: ['small positive', 'large', 'non-positive']}
```

A guard applies to whichever branch of an alternative matched.
A falsy guard does not retry the alternative's other branches:

```frost
match [1, 2] {
    [a, _] | [_, a] if: a == 2 => 'second',
    _ => 'next arm',
}
#= {result: 'next arm'}
```

An arm has at most one guard, after its whole pattern: a guard cannot go inside a nested pattern or on a single branch of an alternative.
The colon is required, and it must be on the same line as `if`; the condition may start on the next line.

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

An error raised while matching, by a part of a pattern or by a guard, stops matching at once: no other branch or arm is tried (see [`lang.errors`]).

### Names inside a pattern

A pattern's expressions are its value patterns, computed keys, and format String interpolations.
They can read the names in scope around the pattern, and names bound by parts of the pattern that have already matched.
A name is bound once its part has matched; an `as` name, once its whole Array or Map pattern has matched.
So an expression cannot read a name bound by a later part, by its own entry, or by the `as` around it.
It reads that name's binding from the scope around the pattern instead, if there is one; otherwise the name is not defined, and the script is rejected.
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

Within an alternative, a branch never reads names from an earlier branch.

## Layout

Inside the brackets of an Array or Map pattern, and inside a `match`'s braces, a pattern may span lines freely, including around `|`, `is`, `as`, and a guard (see [`lang.lexical`] for the few parts that stay on one line):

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

Outside brackets, a `def` pattern ends at the end of the line, as any statement does.
