# Functions

Functions are where Frost's work gets done.
This page shows how to write them: lambdas, `defn`, bodies with several statements, recursion, and the short `$(...)` form.
A function is a value like any other, so you can bind it, pass it to another function, and return it from one.
Along the way, you write two helpers for the shop's orders, `line_total` and `describe`, which later pages use.

## Lambdas

A lambda creates a function.
Write `fn`, then the parameters, then `->` and the body.
Call a function by writing its arguments in parentheses after it:

```frost
def add_one = fn x -> x + 1
def add = fn x, y -> x + y
def answer = fn -> 42

[add_one(1), add(2, 3), answer()]
#= {result: [2, 5, 42]}
```

A lambda can have no parameters, like `answer`.
You call it with empty parentheses.
The parameters may also be written in parentheses, as in `fn (x, y) -> x + y` or `fn () -> 42`.

Defining a function does not run its body.
The body runs each time the function is called.

## Defining functions with defn

Most named functions are written with `defn`:

```frost
defn line_total(order) -> order.qty * order.price

line_total({item: 'apple', qty: 3, price: 2})
#= {result: 6}
```

`defn line_total(order) -> ...` is shorthand for `def line_total = fn line_total(order) -> ...`.
The second `line_total` is the function name, which lets the function call itself (see Recursion, below).
Like any definition, it binds a name.
That name cannot be bound again in the same scope (see [`lang.bindings`]).
The parentheses after the name are required, even with no parameters: `defn greet() -> 'hello'`.

If you know other languages, two habits may get in the way.
Frost has no `function` keyword, and `def` does not take parameters.
Both of these lines are rejected:

```rejected-frost
function line_total(order) { return order.qty * order.price }
def line_total(order): order.qty * order.price
```

Write `defn line_total(order) -> ...` instead.

## Block bodies

A body that needs several statements goes in braces.
Separate the statements with line breaks or `;`.
The body's value is its last expression:

```frost
defn describe(order) -> {
    def total = order.qty * order.price
    $'${order.qty} x ${order.item}: ${total}'
}

describe({item: 'apple', qty: 3, price: 2})
#= {result: '3 x apple: 6'}
```

A function body needs no `do`: write `fn x -> { ... }`.
You need `do { ... }` for statements in other places, such as an `if` branch (see [Making decisions](frost:intro.decisions)).

There is no `return`.
A function's value is always its last expression, so this is rejected:

```rejected-frost
defn line_total(order) -> {
    return order.qty * order.price
}
```

Write the value itself as the last expression.
To give different values in different cases, make the last expression an `if` or a `match` (see [`lang.expressions`]).

One catch: braces after `->` can also be a Map literal.
They are a Map when they are empty, or when they start with a name followed by `:`, `,`, or `}`.
So `fn x -> { x }` returns the Map `{x: x}`, not the value of `x`.
To return a single value, leave the braces off.
Here are the two forms side by side:

```frost
[(fn x -> { x })(5), (fn x -> x)(5)]
#= {result: [{x: 5}, 5]}
```

[`lang.functions`] has the full rule, which also covers braces that start with a key in square brackets.

## Recursion

A function made with `defn` can call itself by its name.
Here is the classic example:

```frost
defn factorial(n) -> if n <= 1: 1 else: n * factorial(n - 1)

factorial(5)
#= {result: 120}
```

A plain lambda bound with `def` cannot do this.
Inside the lambda, the name `factorial` is not bound yet, so this is rejected:

```rejected-frost
def factorial = fn n -> if n <= 1: 1 else: n * factorial(n - 1)
```

Use `defn` instead.
Or name the lambda itself: write a function name after `fn`, with the parameters in parentheses.
The function name is bound only inside the lambda, so the lambda can call itself.
A lambda with a function name is called a named lambda:

```frost
def factorial = fn factorial(n) -> if n <= 1: 1 else: n * factorial(n - 1)

factorial(5)
#= {result: 120}
```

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

A lambda can use the bindings around it.
It keeps them, even after the scope that made them ends.
A function together with the bindings it captured is called a closure:

```frost
defn with_tax(percent) -> fn price -> price + price * percent / 100

def add_vat = with_tax(20)
def add_sales_tax = with_tax(5)

[add_vat(50), add_sales_tax(40)]
#= {result: [60, 42]}
```

Each call of `with_tax` makes a new function, with its own `percent`.
Values never change, and bindings are never reassigned.
So a captured value is always the value it had when the lambda was made.

## Arity

A function made with `fn` or `defn` must be called with exactly one argument for each parameter.
More or fewer arguments raise an error:

```frost
defn line_total(order) -> order.qty * order.price

line_total({item: 'apple', qty: 3, price: 2}, 'extra')
#= {raises: 'expects 1 argument'}
```

A rest parameter, in the next section, lets a lambda take extra arguments.

## Rest parameters

A rest parameter gathers any extra arguments into an Array.
Write it as `...` followed by a name of your choice.
It must be the last parameter.
Here the rest parameter is `...items`:

```frost
def tag = fn label, ...items -> items @ map(fn item -> $'[${label}] ${item}')

tag('good', 'cheese', 'cats')
#= {result: ['[good] cheese', '[good] cats']}
```

Here [`global@map`] calls a function on each element of an Array, and gives back the Array of results.
The next page covers it properly.

With no extra arguments, the rest parameter is an empty Array.
The other parameters still need one argument each, so `tag` needs at least one argument.

## Abbreviated lambdas

For a short throwaway function, `$(...)` saves some typing.
Inside it, `$` is the first argument.
`$1` to `$9` are the arguments by position, so `$1` is the same as `$`.
`$$` gathers the arguments after the highest-numbered placeholder used into an Array, like a rest parameter.
Here are all three in use:

```frost
def double = $($ * 2)
def subtract = $($1 - $2)
def first_and_rest = $([$1, $$])

[
    double(21),
    subtract(10, 3),
    first_and_rest(1, 2, 3),
    [1, 2, 3] @ map($($ * $)),
]
#= {result: [42, 7, [1, [2, 3]], [1, 4, 9]]}
```

An abbreviated lambda takes as many arguments as its highest-numbered placeholder, so `double` takes one and `subtract` takes two.
With `$$`, it also takes any number more.

Keep them short.
Once the argument needs a name to make sense, write a `fn`.
An abbreviated lambda cannot contain another one.

## Globals are functions too

The globals are functions like the ones you write, so you can pass them around.
[`global@to_upper`] and [`global@len`] fit right into `map`:

```frost
def items = ['apple', 'pear']
[items @ map(to_upper), items @ map(len)]
#= {result: [['APPLE', 'PEAR'], [5, 4]]}
```

Each binary operator except `and` and `or` has a matching global, which you can pass wherever a function is wanted.
(Those two short-circuit, which a function cannot do, so they have none.)
[`global@plus`] is `fn (a, b) -> a + b`, [`global@times`] multiplies, and so on; [`lang.operators`] lists them:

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

Together with rest parameters, `call` makes it easy to write small higher-order functions (functions that take or make functions).
This one fixes a function's first arguments and leaves the rest for later:

```frost
defn fix_first(f, ...outer) -> fn (...inner) -> call(f, outer + inner)

def add_ten = fix_first(plus, 10)
add_ten(5)
#= {result: 15}
```

Frost's [`global@curry`] does exactly this: it fixes a function's first arguments (partial application).
[`global@compose`] chains functions, and several more globals build and adapt functions.

[`lang.functions`] has the full rules for functions and a table of every global that works with functions.
Next, [Working through collections](frost:intro.iteration) puts functions to work on every element of a collection.
