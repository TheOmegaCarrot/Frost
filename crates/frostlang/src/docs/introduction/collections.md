# Arrays and Maps

Single values only go so far.
Frost has two types for holding several values at once.
An Array is an ordered list of elements.
A Map is a collection of entries, and each entry is a key with its value.
This page shows how to write them, read them, make updated copies of them, and take them apart with `def`.
By the end, the shop's orders are an Array of Maps, ready for the functions of the next pages.

## Arrays

To write an Array, put its elements in square brackets, separated by commas.
The elements may be any values, in any mix, and an Array may hold other Arrays.
[`global@len`] counts an Array's elements, as it counts a String's characters:

```frost
def prices = [2, 3, 2]
def mixed = ['apple', 3, 2.5, null, [1, 2]]

[len(prices), len(mixed)]
#= {result: [3, 5]}
```

Indexing reads one element: `xs[0]` is the first.
A negative index counts from the end, so `xs[-1]` is the last.
An index out of range gives `null`, not an error:

```frost
def fruits = ['apple', 'pear', 'plum']
[fruits[0], fruits[2], fruits[-1], fruits[3]]
#= {result: ['apple', 'plum', 'plum', null]}
```

Inside the brackets, line breaks may appear freely, such as between elements.
The commas are still needed.
A comma after the last element is allowed, which helps when each element has its own line:

```frost
def primes = [
    2,
    3,
    5,
    7,
    11,
]

len(primes)
#= {result: 5}
```

## Maps

To write a Map, put its entries in braces, separated by commas.
Each entry is a key, a colon, and a value.
Indexing reads an entry by its key, as it reads an Array's element by its index.
Here is one order from the shop, and its total:

```frost
def order = {item: 'apple', qty: 3, price: 2}
order['qty'] * order['price']
#= {result: 6}
```

A key written as a name, like `item`, is the String key `'item'`.
Any other key goes in square brackets.
Inside the brackets you may write any expression, as long as its value is a valid key (see below).
Here the keys are a String that is not a name, a number, a Bool, and the value of `field`:

```frost
def field = 'price'
def m = {['my-key']: 1, [1]: 'one', [true]: 'yes', [field]: 2}

[m['my-key'], m[1], m[true], m['price']]
#= {result: [1, 'one', 'yes', 2]}
```

A name alone is a shorthand entry: `{item, qty}` is the same as `{item: item, qty: qty}`.

```frost
def item = 'pear'
def qty = 1

{item, qty, price: 3}
#= {result: {item: 'pear', price: 3, qty: 1}}
```

A Map may span lines the same way an Array does, and a comma after the last entry is allowed:

```frost
def order = {
    item: 'apple',
    qty: 3,
    price: 2,
}

order['item']
#= {result: 'apple'}
```

Each key must stay on the same line as its colon, though.

An entry's value may be any value, including an Array or another Map.
Keys are more limited.
A key must be a Bool, Int, Float, String, or Bytes.
A key of any other type raises an error.
Here the key is an Array:

```frost
def pair = [1, 2]
{[pair]: 'pair'}
#= {raises: 'Map key'}
```

## Reading a Map

There are two ways to read an entry.
Field access, `order.qty`, reads a key written as a name.
Indexing, `order['qty']`, reads any key, including one computed while the script runs.
When the key is present, both give the same value:

```frost
def order = {item: 'apple', qty: 3, price: 2}
def field = 'price'

[order.qty, order['qty'], order[field]]
#= {result: [3, 3, 2]}
```

When the key is missing, they differ.
Field access raises an error:

```frost
def order = {item: 'apple', qty: 3, price: 2}
order.qyt
#= {raises: 'no value'}
```

Indexing gives `null` instead.
Since `null` is falsy, `m['k'] or default` reads an entry that may be missing and gives a fallback.
(The fallback is also used when the entry's value is `false`.)

```frost
def order = {item: 'apple', qty: 3, price: 2}
[order['coupon'], order['coupon'] or 'none']
#= {result: [null, 'none']}
```

Use field access when the key must be there, so that a typo is caught.
Use indexing when the key may be missing.

## Key order

A Map keeps its entries sorted by key, regardless of the order you write them in.
[`global@keys`] and [`global@values`] list a Map's keys and values in that order.
Printing a Map shows its entries in that order too.

```frost
def order = {qty: 3, item: 'apple', price: 2}

[order @ keys(), order @ values()]
#= {result: [['item', 'price', 'qty'], ['apple', 2, 3]]}
```

Two Maps with the same entries are equal, whatever order they were written in.
[`lang.types.collections`] gives the full ordering rule for keys of every type.

## Making updated copies

A value never changes once it is made, and Arrays and Maps are values like any other (see [`lang.types`]).
So you never change an Array or a Map.
Instead, you make a new one from the old one.

`+` joins two Arrays end to end:

```frost
[1, 2] + [3, 4]
#= {result: [1, 2, 3, 4]}
```

On two Maps, `+` merges them.
The result has the entries of both.
Where both have the same key, the value on the right wins.
So `order + {qty: 4}` is a new order with a different quantity, and `order` itself stays the same:

```frost
def order = {item: 'apple', qty: 3, price: 2}
def bigger = order + {qty: 4}

[bigger, order]
#= {result: [{item: 'apple', price: 2, qty: 4}, {item: 'apple', price: 2, qty: 3}]}
```

The merge goes only one level deep.
A Map nested inside is replaced whole, not merged:

```frost
{size: {w: 1, h: 2}} + {size: {w: 5}}
#= {result: {size: {w: 5}}}
```

Many languages let you assign to an entry or element.
Frost does not, so this is rejected:

```rejected-frost
order.qty = 4
```

Write `def bigger = order + {qty: 4}` instead, and use the new name from then on.

## Destructuring with def

A `def` can take a collection apart and bind several names at once.
This is called destructuring.
An Array pattern binds elements by position.
A rest binding, `...` and a name, collects the remaining elements into an Array.
You choose the name; here it is `others`:

```frost
def [first, second, ...others] = [2, 3, 5, 7, 11]

[first, second, others]
#= {result: [2, 3, [5, 7, 11]]}
```

A Map pattern binds entries by key.
`{item}` binds the name `item` to the value of the `'item'` entry.
`qty: n` binds the value of the `'qty'` entry to the name `n`.

```frost
def order = {item: 'apple', qty: 3, price: 2}
def {item, qty: n} = order

$'${n} x ${item}'
#= {result: '3 x apple'}
```

A Map pattern does not need to name every key.
Every key it names must be present, though.
To make a key optional, mark it with `?`, as in `{coupon?}`; if the key is missing, the name is bound to `null`.

An Array pattern without a rest binding needs exactly as many elements as it names.
With one, such as `...tail`, it needs at least that many.
If a `def`'s pattern does not match, the `def` raises an error:

```frost
def [a, b] = [1, 2, 3]
a + b
#= {raises: 'does not match'}
```

`match` uses these same patterns, and does much more with them; [Pattern matching](frost:intro.matching) covers it.

## A few useful globals

A handful of globals answer the everyday questions about collections.
You have met `keys` and `values` already.
[`global@has`] tells whether a Map has a key, or an Array has an index.
Unlike indexing, it can tell a missing key from an entry whose value is `null`:

```frost
def order = {item: 'pear', coupon: null}
def letters = ['a', 'b']

[order @ has('coupon'), order @ has('qty'), letters @ has(1), letters @ has(2)]
#= {result: [true, false, true, false]}
```

[`global@dig`] follows a path of keys and indexes into nested collections.
It gives `null` if any step is missing:

```frost
def shop = {orders: [{item: 'apple'}, {item: 'pear', coupon: 'HALF'}]}

[
    shop @ dig('orders', 1, 'coupon'),
    shop @ dig('orders', 0, 'coupon'),
    shop @ dig('refunds', 0),
]
#= {result: ['HALF', null, null]}
```

[`global@range`] makes an Array of Ints.
`range(n)` counts from 0 up to, but not including, `n`.
With two arguments, the first is the start and the second is the end.
A third argument is the step:

```frost
[range(4), range(2, 5), range(0, 10, 5)]
#= {result: [[0, 1, 2, 3], [2, 3, 4], [0, 5]]}
```

Each global's link leads to its full description, and [`lang.types.collections`] lists more globals for collections.

## The shop's orders

With Arrays and Maps, the shop's orders become data: an Array with one Map per order.
The pear order has a coupon; the others have no `coupon` key at all.

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3, coupon: 'HALF'},
    {item: 'apple', qty: 5, price: 2},
]

def {item, qty} = orders[1]

[
    len(orders),
    $'${qty} x ${item}',
    orders[1]['coupon'],
    orders[0]['coupon'] or 'none',
]
#= {result: [3, '1 x pear', 'HALF', 'none']}
```

For the full story of Arrays and Maps, see [`lang.types.collections`].
`+` is on [`lang.operators`], and `def` and its patterns are on [`lang.bindings`] and [`lang.patterns`].

Next, [Functions](frost:intro.functions) writes helper functions that work on these orders; later pages total, sort, and group them.
