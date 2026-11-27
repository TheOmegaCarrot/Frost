# Arrays and Maps

Single values only go so far.
Frost has two structured types for holding several values at once:
an Array is an ordered sequence of elements, and a Map is a collection of entries, each a key with its value.
This page shows how to write them, how to read them, how to make changed copies of them, and how to pull them apart with `def`.
By the end, the shop's orders are an Array of Maps, ready for the functions of the next pages.

## Arrays

An Array is written as its elements in square brackets, separated by commas.
The elements may be any values, in any mix, and Arrays nest.
[`global@len`] counts an Array's elements, as it counts a String's characters:

```frost
def prices = [2, 3, 2]
def mixed = ['apple', 3, 2.5, null, [1, 2]]
[len(prices), len(mixed)]
#= {result: [3, 5]}
```

Indexing reads one element: `xs[0]` is the first.
A negative index counts from the end, so `xs[-1]` is the last.
An index out of range gives `null` rather than an error:

```frost
def fruits = ['apple', 'pear', 'plum']
[fruits[0], fruits[2], fruits[-1], fruits[3]]
#= {result: ['apple', 'plum', 'plum', null]}
```

A long Array may span lines, one element per line, as the shop's orders do at the end of this page.
Elements on separate lines still need their commas, and a comma after the last element is permitted.

## Maps

A Map is written as its entries in braces.
Each entry is a key, a colon, and a value.
Indexing reads an entry by its key, as it reads an Array's element by its index.
Here is one order from the shop, and its total:

```frost
def order = {item: 'apple', qty: 3, price: 2}
order['qty'] * order['price']
#= {result: 6}
```

A key written as a name, like `item`, is the String key `'item'`.
Any other key goes in brackets, whether a String that is not a name or a key of another type:

```frost
def m = {['my-key']: 1, [1]: 'one', [true]: 'yes'}
[m['my-key'], m[1], m[true]]
#= {result: [1, 'one', 'yes']}
```

A key may be a Bool, Int, Float, String, or Bytes, and nothing else.
A key of any other type raises an error:

```frost
{[[1, 2]]: 'pair'}
#= {raises: 'Type Array is not a valid Map key'}
```

An entry's value, though, may be any value at all, including an Array or another Map.

A name alone is a shorthand entry: `{item, qty}` is `{item: item, qty: qty}`.

```frost
def item = 'pear'
def qty = 1
{item, qty, price: 3}
#= {result: {item: 'pear', qty: 1, price: 3}}
```

## Reading a Map

There are two ways to read an entry.
Field access, `order.qty`, reads a key written as a name.
Indexing, `order['qty']`, reads any key, including one computed as the script runs.
For a key that is present, the two agree:

```frost
def order = {item: 'apple', qty: 3, price: 2}
def field = 'price'
[order.qty, order['qty'], order[field]]
#= {result: [3, 3, 2]}
```

They differ for a key that is missing, and this is the difference to remember.
Field access raises an error, suggesting a near key if the Map has one:

```frost
def order = {item: 'apple', qty: 3, price: 2}
order.qyt
#= {raises: 'did you mean "qty"?'}
```

Indexing gives `null` instead.
Since `null` is falsy, `m['k'] or default` reads an entry that may be missing, with a fallback:

```frost
def order = {item: 'apple', qty: 3, price: 2}
[order['coupon'], order['coupon'] or 'none']
#= {result: [null, 'none']}
```

Use field access when the key must be there, so that a typo is caught.
Use indexing when the key may be absent.

## Key order

A Map keeps its entries sorted by key, whatever order they were written in.
[`global@keys`] and [`global@values`] list a Map's keys and values in that order, and printing a Map shows its entries in it too:

```frost
def order = {qty: 3, item: 'apple', price: 2}
[keys(order), values(order)]
#= {result: [['item', 'price', 'qty'], ['apple', 2, 3]]}
```

Two Maps with the same entries are equal, however they were written.
[`lang.types.collections`] gives the full ordering rule for keys of every type.

## Changed copies, not changes

A value never changes once made, and Arrays and Maps are values like any other (see [`lang.types`]).
You never change an order; you make a new one from it.

`+` joins two Arrays end to end:

```frost
[1, 2] + [3, 4]
#= {result: [1, 2, 3, 4]}
```

On two Maps, `+` merges: the result has the entries of both, and where both have a key, the right side's value wins.
So `order + {qty: 4}` is a new order with a different quantity, and `order` itself is unchanged:

```frost
def order = {item: 'apple', qty: 3, price: 2}
def bigger = order + {qty: 4}
[bigger, order]
#= {result: [{item: 'apple', qty: 4, price: 2}, {item: 'apple', qty: 3, price: 2}]}
```

The merge is not recursive: a Map nested inside is replaced whole, not merged:

```frost
{size: {w: 1, h: 2}} + {size: {w: 5}}
#= {result: {size: {w: 5}}}
```

Assigning to an entry or element, a habit from many languages, is rejected:

```rejected-frost
order.qty = 4
```

The error's help gives the working form: "Frost values are immutable; bind an updated value to a new name, like `def m2 = m + {k: v}`".

## Destructuring with def

A `def` can pull a collection apart, binding several names at once.
This is called destructuring.
An Array pattern binds elements by position, and `...rest` gathers the rest into an Array:

```frost
def [first, second, ...rest] = [2, 3, 5, 7, 11]
[first, second, rest]
#= {result: [2, 3, [5, 7, 11]]}
```

A Map pattern binds entries by key.
`{item}` binds the name `item` to the `'item'` entry's value, and `qty: n` binds the `'qty'` entry's value to the name `n`:

```frost
def order = {item: 'apple', qty: 3, price: 2}
def {item, qty: n} = order
$'${n} x ${item}'
#= {result: '3 x apple'}
```

A Map pattern need not name every key, but every key it names must be present, unless marked optional with a `?`, as in `{coupon?}`.
An Array pattern without a rest binding needs exactly the right number of elements.
A `def` whose pattern does not match raises an error:

```frost
def [a, b] = [1, 2, 3]
a + b
#= {raises: 'Pattern does not match: expected an Array of exactly 2 elements'}
```

`match` uses these same patterns, and does much more with them; [Pattern matching](frost:intro.matching) covers it.

## A few useful globals

A handful of globals answer the everyday questions about collections.
You have met `keys` and `values` already.
[`global@has`] tells whether a Map has a key, or an Array an index.
Unlike indexing, it can tell a missing key from an entry whose value is `null`:

```frost
def order = {item: 'pear', coupon: null}
[has(order, 'coupon'), has(order, 'qty'), has(['a', 'b'], 1), has(['a', 'b'], 2)]
#= {result: [true, false, true, false]}
```

[`global@dig`] follows a path of keys and indexes into nested collections, and gives `null` if any step is missing:

```frost
def shop = {orders: [{item: 'apple'}, {item: 'pear', coupon: 'HALF'}]}
[dig(shop, 'orders', 1, 'coupon'), dig(shop, 'orders', 0, 'coupon'), dig(shop, 'refunds', 0)]
#= {result: ['HALF', null, null]}
```

[`global@range`] makes an Array of Ints up to, but not including, an end.
You may also give a start, and then a step:

```frost
[range(4), range(2, 5), range(0, 10, 5)]
#= {result: [[0, 1, 2, 3], [2, 3, 4], [0, 5]]}
```

Each global's entry has the details, and [`lang.types.collections`] lists more.

## The shop's orders

With Arrays and Maps, the shop's orders become data: an Array with one Map per order.
The pear order carries a coupon; the others have no `coupon` key at all.

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3, coupon: 'HALF'},
    {item: 'apple', qty: 5, price: 2},
]
def {item, qty} = orders[1]
[len(orders), $'${qty} x ${item}', orders[1]['coupon'], orders[0]['coupon'] or 'none']
#= {result: [3, '1 x pear', 'HALF', 'none']}
```

For the full story of Arrays and Maps, see [`lang.types.collections`]; `+` is on [`lang.operators`], and `def` and its patterns are on [`lang.bindings`] and [`lang.patterns`].

Next, [Functions](frost:intro.functions) gives these orders their helpers; later pages total, sort, and group them.
