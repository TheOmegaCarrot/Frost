# Working through collections

Frost has no loops.
To do something for every element of a collection, you hand a function to a global that does the walking: `map`, `filter`, `reduce`, or `each`.
This page teaches those four, the threading operator `@` that strings them into readable pipelines, and a handful of other globals worth knowing early.
Along the way, the shop's orders get a total, a few summaries, and a printed receipt.

## No loops

There is no `for`, no `while`, and no list comprehension.
Writing a `for` loop is a compile error, whose help says "Frost has no `for` loop":

```rejected-frost
for item in items: print(item)
```

Functions do the iterating instead.
Here [`global@each`] calls a function once for every element:

```frost
def items = ['apple', 'pear']
each(items, fn item -> print(item))
'done'
#= {result: 'done', printed: ['apple', 'pear']}
```

Anything the globals do not cover, recursion does (see [Functions](frost:intro.functions), and [`lang.functions`] for the full story).
The rule itself is on [`lang.overview`].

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
[totals, filter(totals, fn total -> total > 5)]
#= {result: [[6, 3, 10], [6, 10]]}
```

As always, `orders` itself is unchanged: `map` and `filter` build new Arrays.

## Reduce

[`global@reduce`] combines the elements into one value.
Its function takes the value so far and the next element, and gives the new value so far.
Given only a function, `reduce` starts from the first element.
Given an initial value before the function, it starts from that:

```frost
[
    reduce([6, 3, 10], fn total, x -> total + x),
    reduce([6, 3, 10], 100, fn total, x -> total + x),
    reduce([6, 3, 10], fn so_far, x -> $'(${so_far} + ${x})'),
]
#= {result: [19, 119, '((6 + 3) + 10)']}
```

The third element writes out each step: it starts from `6`, then combines the value so far with each next element.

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
[[6, 3, 10] @ reduce(0, plus), reduce([6, 3, 10], 0, plus)]
#= {result: [19, 19]}
```

Since every collection global takes its collection first, a chain of `@` reads left to right, one step after another.
Here is the shop's total again, from orders to line totals to their sum:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3, coupon: 'HALF'},
    {item: 'apple', qty: 5, price: 2},
]
defn line_total(order) -> order.qty * order.price
orders @ map(line_total) @ reduce(0, plus)
#= {result: 19}
```

The right side of `@` must be a call, with its parentheses, even when there are no other arguments.
Leaving them off is the compile error "the right side of `@` must be a call":

```rejected-frost
[6, 3, 10] @ len
```

The working form:

```frost
[6, 3, 10] @ len()
#= {result: 3}
```

### Long chains

When a chain grows long, put one step on each line.
Wrap the whole chain in parentheses, and start each line with `@`:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3, coupon: 'HALF'},
    {item: 'apple', qty: 5, price: 2},
]
(
    orders
    @ filter(fn order -> order.item == 'apple')
    @ map(fn order -> order.qty)
    @ reduce(0, plus)
)
#= {result: 8}
```

A line starting with `@` continues the line before even without the parentheses (see [`lang.lexical`]).
It joins the two exactly as if they were one line, though, so `@` threads only the operand just before it.
After `xs + ys`, a continued `@ sorted()` sorts only `ys`:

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
`orders.map(line_total)` is field access, not a call of the global `map`.
On an Array, it raises an error:

```frost
def orders = [{item: 'apple', qty: 3, price: 2}]
defn line_total(order) -> order.qty * order.price
orders.map(line_total)
#= {raises: 'Cannot index value of type Array'}
```

Write `orders @ map(line_total)` instead.
[`lang.expressions`] covers threading and field access in full.

## Over a Map

`map`, `filter`, `reduce`, and `each` also walk a Map's entries, in key order.
For a Map, the function takes the key and the value (for `reduce`, after the value so far):

```frost
def prices = {apple: 2, pear: 3, plum: 4}
prices @ filter(fn item, price -> price > 2)
#= {result: {pear: 3, plum: 4}}
```

Each global's entry has the details: [`global@map`], for one, says what its function must give for a Map.

## A few more globals

A handful of globals come up again and again.
Each takes its collection first, so each threads with `@`.

[`global@sum`] adds up an Array.
Like `reduce` without an initial value, it gives `null` for an empty Array:

```frost
[sum([6, 3, 10]), sum([])]
#= {result: [19, null]}
```

[`global@sorted`] sorts an Array, smallest first.
[`global@sort_by`] sorts the elements by what its function gives for each:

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
Not every order has a coupon, so this reads the key by indexing, which gives `null` for a missing key:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3, coupon: 'HALF'},
]
[
    orders @ find(fn order -> order['coupon']),
    orders @ find(fn order -> order.qty > 10),
]
#= {result: [{item: 'pear', qty: 1, price: 3, coupon: 'HALF'}, null]}
```

[`global@any`] tells whether the function is truthy for some element, and [`global@all`] whether it is for every one:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
]
[
    orders @ any(fn order -> order.qty > 2),
    orders @ all(fn order -> order.qty > 2),
]
#= {result: [true, false]}
```

[`global@group_by`] gathers the elements into a Map, keyed by what its function gives for each.
[`global@count_by`] counts them instead:

```frost
def orders = [
    {item: 'apple', qty: 3, price: 2},
    {item: 'pear', qty: 1, price: 3},
    {item: 'apple', qty: 5, price: 2},
]
[
    orders @ count_by(fn order -> order.item),
    orders @ group_by(fn order -> order.item) @ map_values(len),
]
#= {result: [{apple: 2, pear: 1}, {apple: 2, pear: 1}]}
```

The second element counts the hard way: it groups the orders, then replaces each group with its length, using `map_values` from the table below.

A few others, each with its own entry:

| Global | What it does |
|---|---|
| [`global@reject`] | keeps the elements for which the function is falsy: the opposite of `filter` |
| [`global@flat_map`] | maps each element to an Array, and joins the Arrays into one |
| [`global@take`] | the first `n` elements |
| [`global@drop`] | all but the first `n` elements |
| [`global@zip`] | pairs up the elements of two Arrays: `[[a1, b1], [a2, b2], ...]` |
| [`global@unique`] | the elements without repeats, first occurrence kept |
| [`global@minimum`] | the smallest element |
| [`global@maximum`] | the largest element |
| [`global@map_values`] | a Map with each value replaced by the function's result |

## Words and lines

A String is not an Array, but a few globals turn text into Arrays and back.
[`global@split`] breaks a String at a separator.
[`global@join`] puts an Array of Strings back together, with a separator between each:

```frost
[split('apple,3,2', ','), join(['apple', 'pear'], ' and ')]
#= {result: [['apple', '3', '2'], 'apple and pear']}
```

With those two, every piece of the sentence pipeline from the [welcome page](frost:intro.welcome) is now familiar:

```frost
def sentence = 'the quick brown fox jumps over the lazy dog'
(
    split(sentence, ' ')
    @ filter(fn w -> len(w) > 3)
    @ map(to_upper)
    @ join(', ')
)
#= {result: 'QUICK, BROWN, JUMPS, OVER, LAZY'}
```

[`global@lines`] splits text into its lines.
[`global@trim`] removes whitespace from both ends of a String.
[`global@contains`] tells whether a String holds another String, or an Array an element.
In this example, each `\n` in the String is a line break:

```frost
def text = '  apple,3,2\npear,1,3\nplum,2,4  '
(
    trim(text)
    @ lines()
    @ filter(fn line -> not contains(line, 'pear'))
    @ map(fn line -> split(line, ','))
)
#= {result: [['apple', '3', '2'], ['plum', '2', '4']]}
```

The numbers are still Strings, such as `'3'`; turning them into Ints waits for [When things go wrong](frost:intro.errors), where bad input gets its due.

Next, [Pattern matching](frost:intro.matching) teaches `match`: telling values apart by their shape.
