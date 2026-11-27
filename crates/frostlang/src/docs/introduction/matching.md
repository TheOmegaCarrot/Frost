# Pattern matching

An `if` asks whether something is true; a `match` asks what shape a value has.
A pattern describes a shape, such as "a Map with an `item` and a `qty`", and names the parts you want.
This page works up to a `describe` function for orders that arrive in several shapes.
It also shows that the same patterns work in `def`.

## The `match` expression

A `match` takes a value and a list of arms.
Each arm is written `pattern => result`.
(Frost has no `switch`, and an arm does not start with `case`.)
Frost tries the arms from top to bottom, and the first arm that matches gives the value of the whole `match`:

```frost
defn shelf(item) -> match item {
    'apple' => 'front',
    'pear' => 'back',
    _ => 'ask at the counter',
}

[shelf('apple'), shelf('pear'), shelf('kiwi')]
#= {result: ['front', 'back', 'ask at the counter']}
```

Arms are separated by commas, even when each arm is on its own line.
A comma after the last arm is allowed.
Like `if`, a `match` is an expression, so you can use it anywhere a value can go.
Here, it is the whole body of a function.

The last arm, `_`, is the catch-all arm: it matches any value.
Without one, a value that no arm matches raises an error:

```frost
match 3 {
    1 => 'one',
    2 => 'two',
}
#= {raises: 'match arm'}
```

So end with `_` whenever other values may arrive.

## Literals and alternatives

A literal, such as `0`, `'apple'`, `true`, or `null`, matches a value equal to it.
An alternative, `p1 | p2`, matches a value that matches either pattern.
An alternative can list more than two patterns:

```frost
defn aisle(item) -> match item {
    'apple' | 'pear' => 'fruit',
    'kale' | 'leek' | 'chard' => 'vegetables',
    null => 'nothing to find',
    _ => 'ask at the counter',
}

[aisle('pear'), aisle('leek'), aisle(null)]
#= {result: ['fruit', 'vegetables', 'nothing to find']}
```

`|` works only in patterns.
In an expression it is a compile error; to join two conditions, write `or`.

## Names and value patterns

A bare name in a pattern matches any value and binds it, so the arm can use it.
It always makes a new binding, which hides any existing binding of that name inside the arm.
To compare the value with an existing binding instead, put the name in parentheses: `(wanted)` is a value pattern.
Here is the difference:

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
In the second, `(wanted)` compares `'apple'` with `'pear'`, so it does not match.
The parentheses can hold any expression, such as `(limit + 1)`.

`_`, the discard, matches any value like a name, but binds nothing.
That is why it works as the catch-all arm.

## Type constraints

A type constraint, `n is Int`, matches a value of that type and binds it to `n`.
A constraint can also name a type category, which covers several types.
For example, `Numeric` matches an Int or a Float, and `Nonnull` matches any value except `null`.
To test the type without binding a name, write `_` in place of the name:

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

An Array pattern lists a pattern for each element.
It matches an Array with exactly that many elements, where each element matches the pattern in its place.
`[]` matches the empty Array.
To allow more elements, end the pattern with a rest binding: `...` followed by a name, such as `...rest` or `...others`.
It gathers the remaining elements into an Array, so `[first, ...others]` matches any Array with at least one element.
To allow more elements without naming them, write `..._`:

```frost
defn first_two(xs) -> match xs {
    [] => 'empty',
    [only] => $'just ${only}',
    [a, b, ..._] => $'${a}, then ${b}',
}

[
    first_two([]),
    first_two(['apple']),
    first_two(['apple', 'pear', 'kale']),
]
#= {result: ['empty', 'just apple', 'apple, then pear']}
```

A Map pattern names the keys it needs.
`{item}` binds the value of the `item` entry to the name `item`.
`{qty: n}` binds the value of the `qty` entry to `n`.
The Map may have other keys; the pattern ignores them.
But every key the pattern names must be present; if one is missing, the pattern does not match:

```frost
defn label(order) -> match order {
    {item, qty: n} => $'${n} x ${item}',
    {item} => item,
    _ => 'not an order',
}

[
    label({item: 'apple', qty: 3, price: 2}),
    label({item: 'pear'}),
    label('apple'),
]
#= {result: ['3 x apple', 'pear', 'not an order']}
```

A `?` after a key makes it optional.
`{item, coupon?}` matches a Map that has an `item` entry, with or without a `coupon` entry.
When there is no `coupon` entry, it binds `coupon` to `null`, which works well with `or`:

```frost
defn coupon_of(order) -> match order {
    {item, coupon?} => $'${item}, coupon: ${coupon or 'none'}',
    _ => 'not an order',
}

[
    coupon_of({item: 'apple', qty: 3}),
    coupon_of({item: 'pear', qty: 1, coupon: 'HALF'}),
    coupon_of({qty: 2}),
]
#= {result: ['apple, coupon: none', 'pear, coupon: HALF', 'not an order']}
```

Patterns nest: an element or an entry's value can be any pattern, such as `{item: 'apple' | 'pear'}` or `[{item}, ..._]`.

## Guards

A guard adds a condition to an arm.
You write it after the pattern, as `if:` followed by the condition.
The arm is taken only when the pattern matches and the condition is truthy.
Otherwise, Frost tries the next arm:

```frost
defn sign(n) -> match n {
    x if: x > 0 => 'positive',
    x if: x < 0 => 'negative',
    _ => 'zero',
}

[sign(5), sign(-2), sign(0)]
#= {result: ['positive', 'negative', 'zero']}
```

Note the colon after `if`, as in an `if` expression.
A guard without the colon is a compile error.
This is easy to get wrong if you know guards from other languages:

```rejected-frost
match n {
    x if x > 0 => 'positive',
    _ => 'not positive',
}
```

Write `x if: x > 0 => 'positive'` instead.

## Orders in several shapes

The shop's orders do not all look the same.
Some have a coupon.
A refund is a Map with only a `refund` entry.
And sometimes something else arrives.
One `match` sorts them out:

```frost
defn describe(order) -> match order {
    {item, qty, coupon} => $'${qty} x ${item}, coupon ${coupon}',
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

The first arm takes an order that has a coupon.
An order without one goes on to the second arm, which ignores the `price` it does not name.
A refund has no `item`, so it reaches the third arm.
Anything else, here a String, reaches the catch-all arm.
The order of the arms matters: put the narrower pattern first.

A function can also use an Array pattern with a rest binding to go through an Array by recursion.
This one adds up each order's line total, one element at a time:

```frost
defn line_total(order) -> order.qty * order.price

defn total(orders) -> match orders {
    [] => 0,
    [order, ...remaining] => line_total(order) + total(remaining),
}

total([
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
])
#= {result: 19}
```

In everyday code, [`global@reduce`] does this job (see [Working through collections](frost:intro.iteration)).
But this pair of arms, `[]` and then `[order, ...remaining]`, is worth knowing.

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

`as name` binds the whole value too, not only the parts the pattern names:

```frost
def order = {item: 'pear', qty: 1, price: 3, coupon: 'HALF'}

match order {
    {coupon: 'HALF'} as half_off => half_off + {price: half_off.price * 0.5},
    _ => order,
}
#= {result: {item: 'pear', qty: 1, price: 1.5, coupon: 'HALF'}}
```

Here `+` merges the two Maps, and the `price` on the right replaces the old one (see [Arrays and Maps](frost:intro.collections)).

`as` works only after an Array or Map pattern.
Other patterns do not need it, because a name already binds the whole value.

## Patterns in `def`

The same patterns work in `def`.
You saw this in [Arrays and Maps](frost:intro.collections), where `def` took Maps and Arrays apart:

```frost
def order = {item: 'apple', qty: 3, price: 2}
def {item, qty: n} = order
def [first, ...others] = ['apple', 'pear', 'kale']

[item, n, first, others]
#= {result: ['apple', 3, 'apple', ['pear', 'kale']]}
```

A `def` has no next arm to try.
So if its pattern does not match, it raises an error:

```frost
def {item, qty} = {item: 'apple'}
[item, qty]
#= {raises: 'qty'}
```

[`lang.patterns`] has every pattern form, [`lang.expressions`] has the full rules for `match` expressions, and [`lang.bindings`] has `def`.

Errors have come up often on this page.
The next page, [When things go wrong](frost:intro.errors), is about what happens when an error is raised, and how to catch it.
