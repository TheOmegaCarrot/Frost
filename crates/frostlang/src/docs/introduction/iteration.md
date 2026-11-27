# Working through collections

Frost has no loops.
To do something for every element of a collection, you pass a function to a global, and the global calls it for each element: `map`, `filter`, `reduce`, or `each`.
This page covers those four, the threading operator `@` that chains them into readable pipelines, and a few other globals worth knowing early.
Along the way, the shop's orders get a total, a few summaries, and a printed receipt.

## Functions instead of loops

In Frost, functions do the iterating.
Here [`global@each`] calls a function once for every element:

```frost
def items = ['apple', 'pear']
each(items, fn item -> print(item))
'done'
#= {result: 'done', printed: ['apple', 'pear']}
```

There is no `for` loop, no `while` loop, and no list comprehension.
Where another language would use a `for` loop, use `each`, as above, or `map` when you want the results.
For anything the globals do not cover, use recursion (see [Functions](frost:intro.functions), and [`lang.functions`] for the full story).
[`lang.overview`] explains how Frost repeats work without loops.

## Map and filter

[`global@map`] calls a function on every element and gives a new Array of the results.
[`global@filter`] keeps the elements for which the function gives a truthy value.
Both take the collection first and the function last.
Here `line_total` is the helper from the previous page:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
]

defn line_total(order) -> order.qty * order.price

def totals = map(orders, line_total)
[totals, filter(totals, $($ > 5))]
#= {result: [[6, 3, 10], [6, 10]]}
```

As always, `orders` itself is unchanged: `map` and `filter` build new Arrays.

## Reduce

[`global@reduce`] combines the elements into one value.
Its function takes the value so far and the next element, and gives the new value so far.
With only a function, `reduce` starts from the first element.
Given an initial value as the middle argument, between the collection and the function, it starts from that value:

```frost
[
    reduce([6, 3, 10], fn (total, x) -> total + x),
    reduce([6, 3, 10], 100, fn (total, x) -> total + x),
    reduce([6, 3, 10], fn (so_far, x) -> $'(${so_far} + ${x})'),
]
#= {result: [19, 119, '((6 + 3) + 10)']}
```

(The parentheses around each lambda's parameters are optional, but among all those commas they make it easier to read.)
The third `reduce` builds a String that shows the steps.
It starts from `6`, combines it with `3`, and then combines that with `10`.

[`global@plus`], from the previous page, is the function `fn a, b -> a + b`, so `reduce(xs, 0, plus)` adds up `xs`.

Reducing an empty Array without an initial value gives `null`, because there is no first element to start from.
When the data may be empty, give an initial value:

```frost
[reduce([], plus), reduce([], 0, plus)]
#= {result: [null, 0]}
```

## Each

`each` calls a function on every element for its effects, such as printing.
Use `map` when you want the results; use `each` when you want something to happen.
Here it prints the receipt's lines, and the script's value is the total:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
]

defn line_total(order) -> order.qty * order.price

each(orders, fn order -> print($'${order.qty} x ${order.item}: ${line_total(order)}'))
reduce(map(orders, line_total), 0, plus)
#= {result: 9, printed: ['3 x apple: 6', '1 x pear: 3']}
```

That last line reads inside out: the first step, `map`, sits in the middle.
Threading puts the steps in reading order.

## Threading

The threading operator `@` passes the value on its left as the first argument of the call on its right.
`a @ f(x)` means `f(a, x)`, and `a @ f()` means `f(a)`.
(It is similar to `|>` in Elixir.)

```frost
[
    [6, 3, 10] @ reduce(0, plus),
    reduce([6, 3, 10], 0, plus),
]
#= {result: [19, 19]}
```

The collection globals take their collection first, so a chain of `@` reads left to right, one step after another.
Here is the shop's total again, from orders to line totals to their sum:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
]

defn line_total(order) -> order.qty * order.price

orders @ map(line_total) @ reduce(0, plus)
#= {result: 19}
```

The right side of `@` is always a call, so it keeps its parentheses even when there are no other arguments:

```frost
[6, 3, 10] @ len()
#= {result: 3}
```

Without them, it is rejected:

```rejected-frost
[6, 3, 10] @ len
```

### Long chains

A long chain can span several lines.
A line that starts with `@` continues the line before it, so each step can go on its own line (see [`lang.lexical`]).
Here each step is on its own line, starting with `@`:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
]

orders
    @ filter($($.item == 'apple'))
    @ map($($.qty))
    @ reduce(0, plus)
#= {result: 8}
```

Inside parentheses, line breaks are ignored, so a line inside them may also end with `@`.

`@` binds more tightly than operators such as `+`, even across a line break.
So it threads only the operand just before it: in `xs + ys @ sorted()`, only `ys` is sorted.

```frost
def xs = [3, 1, 2]
def ys = [5, 4]
[
    xs + ys
        @ sorted(),
    (xs + ys) @ sorted(),
]
#= {result: [[3, 1, 2, 4, 5], [1, 2, 3, 4, 5]]}
```

To thread a whole expression, put it in parentheses first, as the second element does.

### No methods

Frost values have no methods.
To apply a global to a value, call the global, or thread the value into it: `orders @ map(line_total)`.
Writing `orders.map(line_total)` instead is field access, not a call of the global `map`.
Field access reads a Map's entry, so on an Array it raises an error:

```frost
def orders = [{item: 'apple', qty: 3, price: 2}]

defn line_total(order) -> order.qty * order.price

orders.map(line_total)
#= {raises: 'cannot index'}
```

[`lang.expressions`] covers threading and field access in full.

## Over a Map

`map`, `filter`, `reduce`, and `each` also work on a Map.
They visit its entries in key order.
For a Map, the function takes the key and the value:

```frost
def prices = {apple: 2, pear: 3, plum: 4}
prices @ filter(fn item, price -> price > 2)
#= {result: {pear: 3, plum: 4}}
```

`reduce`'s function takes the value so far, then the key and the value.
Reducing a Map needs an initial value:

```frost
def prices = {apple: 2, pear: 3, plum: 4}
prices @ reduce(0, fn (total, item, price) -> total + price)
#= {result: 9}
```

When `map` works on a Map, its function gives a Map for each entry, and `map` merges them into one Map.
Each global's entry has the details.

## A few more globals

A few more globals come up again and again.
Each takes its collection first, so each threads with `@`.

[`global@sum`] adds up an Array.
Like `reduce` without an initial value, it gives `null` for an empty Array:

```frost
[sum([6, 3, 10]), sum([])]
#= {result: [19, null]}
```

[`global@sorted`] sorts an Array, smallest first.
[`global@sort_by`] sorts the elements by what its function gives for each one:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
]

defn line_total(order) -> order.qty * order.price

[
    sorted(['pear', 'apple', 'plum']),
    orders @ sort_by(line_total) @ map(line_total),
]
#= {result: [['apple', 'pear', 'plum'], [3, 6, 10]]}
```

[`global@find`] gives the first element for which its function is truthy, or `null` when there is none.
Not every order has a coupon.
`order.coupon` would raise an error on an order without one, but indexing, `order['coupon']`, gives `null` for a missing key:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3, coupon: 'HALF'},
]

[
    orders @ find(fn order -> order['coupon']),
    orders @ find($($.qty > 10)),
]
#= {result: [{item: 'pear', qty: 1, price: 3, coupon: 'HALF'}, null]}
```

[`global@any`] tells whether the function is truthy for at least one element.
[`global@all`] tells whether it is truthy for every element:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
]
[
    orders @ any($($.qty > 2)),
    orders @ all($($.qty > 2)),
]
#= {result: [true, false]}
```

[`global@group_by`] gathers the elements into a Map, keyed by what its function gives for each one.
[`global@count_by`] counts them instead:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
]
[
    orders @ count_by($($.item)),
    orders @ group_by($($.item)) @ map_values(len),
]
#= {result: [{apple: 2, pear: 1}, {apple: 2, pear: 1}]}
```

The second element counts the hard way.
It groups the orders, then replaces each group with its length, using [`global@map_values`], which applies a function to each value of a Map.

A few others, each with its own entry:

| Global | What it does |
|---|---|
| [`global@reject`] | keeps the elements for which the function is falsy: the opposite of `filter` |
| [`global@flat_map`] | maps each element to an Array, and joins the Arrays into one |
| [`global@take`] | the first `n` elements |
| [`global@drop`] | all but the first `n` elements |
| [`global@zip`] | pairs up the elements of two Arrays: `[[a1, b1], [a2, b2], ...]` |
| [`global@unique`] | the elements without repeats, keeping the first of each |
| [`global@minimum`] | the smallest element |
| [`global@maximum`] | the largest element |

## Words and lines

A String is not an Array, but a few globals turn text into Arrays and back.
[`global@split`] breaks a String at a separator.
[`global@join`] puts an Array of Strings back together, with a separator between them:

```frost
def line = 'apple,3,2'
def items = ['apple', 'pear']

[line @ split(','), items @ join(' and ')]
#= {result: [['apple', '3', '2'], 'apple and pear']}
```

Now you know every piece of the sentence pipeline from the [welcome page](frost:intro.welcome):

```frost
def sentence = 'the quick brown fox jumps over the lazy dog'

sentence
    @ split(' ')
    @ filter(fn w -> len(w) > 3)
    @ map(to_upper)
    @ join(', ')
#= {result: 'QUICK, BROWN, JUMPS, OVER, LAZY'}
```

[`global@lines`] splits text into its lines.
[`global@trim`] removes whitespace from both ends of a String.
[`global@contains`] tells whether a String contains another String, or whether an Array contains an element.
In this example, each `\n` in the String is a line break:

```frost
def text = '  apple,3,2\npear,1,3\nplum,2,4  '

text
    @ trim()
    @ lines()
    @ filter($(not $ @ contains('pear')))
    @ map($($ @ split(',')))
#= {result: [['apple', '3', '2'], ['plum', '2', '4']]}
```

The numbers are still Strings, such as `'3'`.
Turning them into Ints comes later, in [When things go wrong](frost:intro.errors), together with handling bad input.

Next, [Pattern matching](frost:intro.matching) teaches `match`: telling values apart by their shape.
