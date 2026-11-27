# Functions

Functions are where Frost's work gets done.
This page shows how to write them: lambdas, `defn`, bodies with several statements, recursion, and the short `$(...)` form.
A function is a value like any other, so you can bind it, pass it to another function, and return it from one.
Along the way, the shop's orders gain two helpers, `line_total` and `describe`, which later pages lean on.

## Lambdas

A lambda makes a function: `fn`, its parameters, `->`, and a body.
Call a function by writing its arguments in parentheses after it:

```frost
def add_one = fn x -> x + 1
def add = fn x, y -> x + y
def answer = fn -> 42
[add_one(1), add(2, 3), answer()]
#= {result: [2, 5, 42]}
```

A lambda with no parameters, like `answer`, is written `fn -> ...` and called with empty parentheses.
Defining a function does not run its body; each call does.

## Defining functions with defn

Most named functions are written with `defn`:

```frost
defn line_total(order) -> order.qty * order.price
line_total({item: 'apple', qty: 3, price: 2})
#= {result: 6}
```

`defn line_total(order) -> ...` is shorthand for `def line_total = fn line_total(order) -> ...`.
Like any definition, it binds a name, and that name cannot be bound again in the same scope (see [`lang.bindings`]).
The parentheses are required, even with no parameters: `defn greet() -> 'hello'`.

## Block bodies

A body that needs several statements goes in braces.
The statements are separated by line breaks or `;`, and the body's value is its last expression:

```frost
defn describe(order) -> {
    def total = order.qty * order.price
    $'${order.qty} x ${order.item}: ${total}'
}
describe({item: 'apple', qty: 3, price: 2})
#= {result: '3 x apple: 6'}
```

A function body needs no `do`: write `fn x -> { ... }`.
`do { ... }` is for statements in other places, such as an `if` branch (see [Making decisions](frost:intro.decisions)).

One catch: braces that read as a Map literal are a Map, so `fn x -> { x }` gives a Map with one shorthand entry, not the value of `x`.
To give a single value, leave the braces off: `fn x -> x`.
[`lang.functions`] has the full rule.

## No function keyword, no return

Habits from other languages are rejected, and the message points you to the Frost form:

```rejected-frost
function line_total(order) { return order.qty * order.price }
def line_total(order): order.qty * order.price
```

The first is rejected with the help "Frost has no `function`; define a function with `defn line_total(...) -> ...`".
The second is rejected with "`def` takes no parameters", pointing the way: "to define a function, write `defn line_total(...) -> ...`".

There is no `return` either:

```rejected-frost
defn line_total(order) -> {
    return order.qty * order.price
}
```

The help says it: "Frost has no `return`; a function's value is its last expression".
To give different values in different cases, make the last expression an `if` or a `match` (see [`lang.expressions`]).

## Recursion

A function made with `defn` can call itself by its name.
Here is the classic:

```frost
defn factorial(n) -> if n <= 1: 1 else: n * factorial(n - 1)
factorial(5)
#= {result: 120}
```

A plain lambda bound with `def` cannot do this, because the name is not bound yet inside its own definition:

```rejected-frost
def fact = fn n -> if n <= 1: 1 else: n * fact(n - 1)
```

This is rejected with "`fact` is not defined".
Use `defn`, or give the lambda a function name, `fn fact(n) -> ...`, which makes it a named lambda.

## Functions that make functions

A function can return a function.
A lambda whose body is another lambda takes its arguments one call at a time:

```frost
def add = fn x -> fn y -> x + y
def add_two = add(2)
[add_two(3), add(10)(1)]
#= {result: [5, 11]}
```

## Captures

A lambda can use the bindings around it, and it keeps them after the scope that made them ends.
A function together with the bindings it captured is called a closure:

```frost
defn with_tax(percent) -> fn price -> price + price * percent / 100
def add_vat = with_tax(20)
def add_sales_tax = with_tax(5)
[add_vat(50), add_sales_tax(40)]
#= {result: [60, 42]}
```

Each call of `with_tax` makes a new function, with its own `percent`.
Since values never change and bindings are never reassigned, a captured value is always the value it was when the lambda was made.

## Arity

A lambda must be called with as many arguments as it has parameters.
Any other count raises an error:

```frost
defn line_total(order) -> order.qty * order.price
line_total({item: 'apple', qty: 3, price: 2}, 'extra')
#= {raises: 'Function line_total expects 1 argument, but was called with 2'}
```

## Rest parameters

A rest parameter, `...name`, comes last and gathers any extra arguments into an Array:

```frost
def tag = fn label, ...items -> map(items, fn item -> $'[${label}] ${item}')
tag('good', 'cheese', 'cats')
#= {result: ['[good] cheese', '[good] cats']}
```

Here [`global@map`] calls a function on each element of an Array and gives the Array of results; the next page covers it properly.
With no extra arguments, the rest parameter is an empty Array.
A function with a rest parameter takes at least as many arguments as its other parameters.

## Abbreviated lambdas

For a short throwaway function, `$(...)` saves some typing.
Inside it, `$` is the first argument, `$1` to `$9` are the arguments by position, and `$$` is an Array of the rest:

```frost
def double = $($ * 2)
def subtract = $($1 - $2)
[double(21), subtract(10, 3), map([1, 2, 3], $($ * $))]
#= {result: [42, 7, [1, 4, 9]]}
```

Keep them short: once a function needs a name for its argument to make sense, write a `fn`.
An abbreviated lambda cannot hold another one.

## Globals are functions too

The globals are functions like the ones you write, so you can pass them around.
[`global@to_upper`] and [`global@len`] fit right into `map`:

```frost
def items = ['apple', 'pear']
[map(items, to_upper), map(items, len)]
#= {result: [['APPLE', 'PEAR'], [5, 4]]}
```

Each binary operator except `and` and `or` has a global that does the same, for passing where a function is wanted.
[`global@plus`] is `fn a, b -> a + b`, [`global@times`] multiplies, and so on; [`lang.operators`] lists them:

```frost
[plus(2, 3), times(4, 5)]
#= {result: [5, 20]}
```

The next page uses `plus` to add up a whole Array of numbers.

## Calling with an Array of arguments

[`global@call`] calls a function with its arguments in an Array:

```frost
call(plus, [3, 5])
#= {result: 8}
```

Together with rest parameters, `call` makes small higher-order functions (functions that take or make functions) easy to write.
This one fixes a function's first arguments and leaves the rest for later:

```frost
def fix_first = fn f, ...outer -> fn ...inner -> call(f, outer + inner)
def add_ten = fix_first(plus, 10)
add_ten(5)
#= {result: 15}
```

That is what the global [`global@curry`] does.
[`global@compose`] chains functions, and several more globals build and adapt functions; [`lang.functions`] lists them all in its table of globals for functions.

The full rules for functions, with every edge, are on [`lang.functions`].
Next, [Working through collections](frost:intro.iteration) puts functions to work on every element of a collection.
