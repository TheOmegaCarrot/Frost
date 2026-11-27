# Pattern matching

An `if` asks whether something is true; a `match` asks what shape a value has.
A pattern describes a shape, such as "a Map with an `item` and a `qty`", and names the parts you want.
This page builds a `describe` function for orders that arrive in several shapes,
and shows that the same patterns work in `def`.
Every pattern form, with every rule, is on [`lang.patterns`].

## The `match` expression

A `match` takes a value and a list of arms, each written `pattern => result`.
The arms are tried from top to bottom, and the first arm that matches gives the value of the whole `match`:

```frost
defn shelf(item) -> match item {
    'apple' => 'front',
    'pear' => 'back',
    _ => 'ask at the counter',
}
[shelf('apple'), shelf('pear'), shelf('kiwi')]
#= {result: ['front', 'back', 'ask at the counter']}
```

Arms are separated by commas, even across lines.
A trailing comma after the last arm is permitted.
Like `if`, a `match` is an expression, so it goes anywhere a value does: here, it is a function's whole body.

The last arm, `_`, is the catch-all arm: it matches any value.
Without one, a value that no arm matches raises an error:

```frost
match 3 {
    1 => 'one',
    2 => 'two',
}
#= {raises: 'No match arm matches the value: 3'}
```

So end with `_` whenever other values may arrive.

There is no `switch`.
Writing one is a compile error, whose help says "Frost has no `switch`; use `match x { ... }`":

```rejected-frost
switch (item) {
    case 'apple': 'front'
}
```

An arm does not start with `case` either.
The help for that one says "Frost's `match` has no `case`; an arm is written `pattern => result`":

```rejected-frost
match item {
    case 'apple' => 'front',
}
```

## Literals and alternatives

A literal, such as `0`, `'apple'`, `true`, or `null`, matches a value equal to it.
An alternative, `p1 | p2`, matches a value that either side matches:

```frost
defn aisle(item) -> match item {
    'apple' | 'pear' => 'fruit',
    'kale' | 'leek' => 'vegetables',
    null => 'nothing to find',
    _ => 'ask at the counter',
}
[aisle('pear'), aisle('leek'), aisle(null)]
#= {result: ['fruit', 'vegetables', 'nothing to find']}
```

`|` exists only in patterns.
In an expression it is a compile error: to join two conditions, write `or`.

## Names and value patterns

A bare name in a pattern matches any value and binds it, so the arm can use it.
It always binds, even when a binding of that name already exists.
To compare the value with an existing binding instead, put the name in parentheses: `(wanted)` is a value pattern.
The difference:

```frost
def wanted = 'pear'
[
    match 'apple' {
        wanted => $'bound ${wanted}',
    },
    match 'apple' {
        (wanted) => 'the one we want',
        _ => 'something else',
    },
]
#= {result: ['bound apple', 'something else']}
```

In the first `match`, `wanted` is a new name, bound to `'apple'` inside that arm.
In the second, `(wanted)` compares `'apple'` with `'pear'`, which does not match.
The parentheses may hold any expression, such as `(limit + 1)`.

`_` is the discard: it matches any value, like a name, but binds nothing.

## Type constraints

A type constraint, `n is Int`, matches a value of that type and binds it to `n`.
Besides the type names, a constraint may name a type category, which covers several types:
`Numeric` is an Int or a Float, and `Nonnull` is any value but `null`.
With `_` in place of the name, the constraint tests the type without binding anything:

```frost
defn kind(v) -> match v {
    n is Int => $'the Int ${n}',
    s is String => $'the String ${s}',
    _ is Numeric => 'some other number',
    _ => 'something else',
}
[kind(3), kind('three'), kind(3.0), kind(null)]
#= {result: ['the Int 3', 'the String three', 'some other number', 'something else']}
```

[`lang.types`] lists every type and type category.

## Array and Map patterns

An Array pattern matches an Array with exactly as many elements as the pattern lists, each element matching the pattern in its place.
`[]` matches the empty Array.
A rest binding, `...rest`, at the end gathers the remaining elements into an Array, so `[first, ...rest]` matches any Array with at least one element.
Write `..._` to allow more elements without naming them:

```frost
defn first_two(xs) -> match xs {
    [] => 'empty',
    [only] => $'just ${only}',
    [a, b, ..._] => $'${a}, then ${b}',
}
[first_two([]), first_two(['apple']), first_two(['apple', 'pear', 'kale'])]
#= {result: ['empty', 'just apple', 'apple, then pear']}
```

A Map pattern names the keys it needs.
`{item}` binds the `item` entry's value to the name `item`, and `{qty: n}` binds the `qty` entry's value to `n`.
Keys the pattern does not name are ignored, but every key it names must be present: a missing key does not match.

```frost
defn label(order) -> match order {
    {item, qty: n} => $'${n} x ${item}',
    {item} => item,
    _ => 'not an order',
}
[label({item: 'apple', qty: 3, price: 2}), label({item: 'pear'}), label('apple')]
#= {result: ['3 x apple', 'pear', 'not an order']}
```

A `?` after a key makes it optional.
`{coupon?}` matches a Map with or without a `coupon` entry, and binds `coupon` to `null` when there is none, which pairs well with `or`:

```frost
defn coupon_of(order) -> match order {
    {coupon?} => coupon or 'none',
}
[coupon_of({item: 'apple', qty: 3}), coupon_of({item: 'pear', qty: 1, coupon: 'HALF'})]
#= {result: ['none', 'HALF']}
```

Patterns nest: an element or an entry's value can be any pattern, such as `{item: 'apple' | 'pear'}` or `[{item}, ..._]`.

## Guards

A guard adds a condition to an arm.
It follows the pattern, written `if:` and then the condition.
The arm is taken only when the pattern matches and the condition is truthy; otherwise the next arm is tried:

```frost
defn sign(n) -> match n {
    x is Int if: x > 0 => 'positive',
    0 => 'zero',
    _ => 'negative',
}
[sign(5), sign(0), sign(-2)]
#= {result: ['positive', 'zero', 'negative']}
```

Note the colon after `if`, as in an `if` expression.
Without it, the guard is a compile error, whose help reads "a guard is written `if:` before its condition":

```rejected-frost
match n {
    x if x > 0 => 'positive',
    _ => 'not positive',
}
```

## Orders in several shapes

The shop's orders do not all look alike.
Some carry a coupon, a refund is a Map with only a `refund` entry, and now and then something else turns up.
One `match` sorts them out:

```frost
defn describe(order) -> match order {
    {item, qty, coupon?} if: coupon => $'${qty} x ${item}, coupon ${coupon}',
    {item, qty} => $'${qty} x ${item}',
    {refund: amount} => $'refund of ${amount}',
    _ => 'not an order',
}
[
    describe({item: 'apple', qty: 3, price: 2}),
    describe({item: 'pear', qty: 1, price: 3, coupon: 'HALF'}),
    describe({refund: 5}),
    describe('apple'),
]
#= {result: ['3 x apple', '1 x pear, coupon HALF', 'refund of 5', 'not an order']}
```

The first arm takes an order whose coupon is present and truthy.
An order without one falls through to the second arm, which ignores the `price` it does not name.
A refund has no `item`, so it reaches the third arm, and anything else, here a String, reaches the catch-all arm.
The order of the arms matters: put the narrower pattern first.

An Array pattern with a rest binding is also how a function walks an Array by recursion.
This one adds up the orders' totals, one element at a time:

```frost
defn line_total(order) -> order.qty * order.price
defn total(orders) -> match orders {
    [] => 0,
    [first, ...rest] => line_total(first) + total(rest),
}
total([
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
])
#= {result: 19}
```

In everyday code, [`global@reduce`] does this job (see [Working through collections](frost:intro.iteration)), but the shape `[]` then `[first, ...rest]` is worth knowing.

## Several statements in an arm

An arm's result is one expression.
For several statements, use a `do` block, as for an `if` branch (see [Making decisions](frost:intro.decisions)):

```frost
defn check(order) -> match order {
    {qty} if: qty > 10 => do {
        def extra = qty - 10
        $'bulk order, ${extra} over the limit'
    },
    {qty} => $'${qty} ordered',
}
[check({qty: 12}), check({qty: 2})]
#= {result: ['bulk order, 2 over the limit', '2 ordered']}
```

## Binding the whole value with `as`

After an Array or Map pattern, `as name` binds the whole value too, not only the parts the pattern names:

```frost
def order = {item: 'pear', qty: 1, price: 3, coupon: 'HALF'}
match order {
    {coupon: 'HALF'} as half_off => half_off + {price: half_off.price * 0.5},
    _ => order,
}
#= {result: {item: 'pear', qty: 1, price: 1.5, coupon: 'HALF'}}
```

`as` follows only an Array or Map pattern; a name already binds the whole value.

## Patterns in `def`

The same patterns work in `def`, which you met destructuring orders in [Arrays and Maps](frost:intro.collections):

```frost
def order = {item: 'apple', qty: 3, price: 2}
def {item, qty: n} = order
def [first, ...rest] = ['apple', 'pear', 'kale']
[item, n, first, rest]
#= {result: ['apple', 3, 'apple', ['pear', 'kale']]}
```

A `def` has no next arm to try, so a pattern that does not match raises an error, whose message says what did not match:

```frost
def {item, qty} = {item: 'apple'}
[item, qty]
#= {raises: 'Map has no value at key "qty"'}
```

[`lang.patterns`] has every pattern form, [`lang.expressions`] has the rest of `match`, and [`lang.bindings`] has `def`.

Errors have come up often on this page.
The next page, [When things go wrong](frost:intro.errors), is about what happens when one is raised, and how to catch it.
