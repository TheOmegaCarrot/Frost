# Functions

A function is a value that runs code when it is called.
A lambda (`fn x -> ...`) makes a function.
`defn` defines one under a name.
An abbreviated lambda (`$(...)`) makes a short one, with placeholders for its parameters.
A lambda captures the bindings it uses from where it is written.

## Lambdas

A lambda is an expression that makes a function.
It is written `fn`, then the parameters, then `->`, then the body.
Calling the function binds the parameters to the arguments in order and runs the body.
The body's value is the value of the call:

```frost
def add = fn x, y -> x + y
add(2, 3)
#= {result: 5}
```

The parameters may be written bare or in parentheses.
A lambda with no parameters is written `fn -> ...` or `fn () -> ...`.

| Form | Parameters |
|---|---|
| `fn -> body` | none |
| `fn x -> body` | one |
| `fn x, y -> body` | two or more, separated by commas |
| `fn (x, y) -> body` | the same, in parentheses |
| `fn () -> body` | none, in parentheses |

A name between `fn` and the parentheses, as in `fn name(x, y) -> body`, makes a named lambda (see "Named lambdas", below).

A call's value is always the value of the body, so a `return` statement is rejected:

```rejected-frost
defn f(x) -> {
    return x + 1
}
```

Write the value as the body, or as the last expression of a block body: `defn f(x) -> x + 1`.

For how calls are written and evaluated, see [`lang.expressions`].

## Parameters

A parameter is a name or the discard `_`.
A discarded parameter takes its argument and ignores it:

```frost
def second = fn _, y -> y
second(1, 2)
#= {result: 2}
```

A name may appear only once in a lambda's parameters, so `fn x, x -> x` is rejected.
This includes a rest parameter and a named lambda's function name (both below).
The discard `_` may appear any number of times.

A parameter cannot be a pattern, and cannot have a default value or a type annotation.
To destructure an argument or match on it, use `def` or `match` in the body (see [`lang.patterns`]):

```frost
def sum_pair = fn pair -> {
    def [a, b] = pair
    a + b
}
sum_pair([3, 4])
#= {result: 7}
```

For optional settings, a function may take a Map and destructure it with optional keys.
The caller still passes the Map, which may be empty:

```frost
defn greet(name, options) -> {
    def {greeting?} = options
    $'${greeting or "hello"}, ${name}'
}

[greet('Ada', {}), greet('Ada', {greeting: 'hi'})]
#= {result: ['hello, Ada', 'hi, Ada']}
```

### Rest parameters

A rest parameter, `...name`, collects the arguments left over after the other parameters into an Array.
Any name works, as for other parameters.
The Array is empty when there are none:

```frost
def f = fn first, ...others -> [first, others]

[f(1), f(1, 2, 3)]
#= {result: [[1, []], [1, [2, 3]]]}
```

`..._` accepts any number of extra arguments and ignores them.
A lambda has at most one rest parameter, and it must come last.

A call cannot spread an Array into arguments, so `f(...rest)` is rejected.
To pass an Array's elements on as separate arguments, use [`global@call`]:

```frost
defn total(...xs) -> xs @ reduce(0, fn (acc, x) -> acc + x)

defn total_after_first(_, ...tail) -> call(total, tail)

total_after_first(100, 1, 2, 3)
#= {result: 6}
```

## Bodies

A lambda's body is an expression, a block in braces, or a Map literal in braces.

### Expression bodies

An expression body is one expression, and it extends as far to the right as it can.
So in `fn x -> x == 1` or `fn x -> x @ inc()`, everything after `->` is the body; nothing is applied to the lambda:

```frost
defn inc(x) -> x + 1

def f = fn x -> x @ inc()
def is_one = fn x -> x == 1

[f(1), is_one(1)]
#= {result: [2, true]}
```

To apply something to the lambda itself, put the lambda in parentheses.
`(fn x -> x)(5)` calls the lambda, but `fn x -> x(5)` is a lambda that calls its argument.

The body may start on the line after `->`.
For a `->` that starts a line, and a `;` after the body, see [`lang.lexical`].

### Block bodies

A block body is a list of statements in braces, separated by line breaks or `;`, ending with an expression.
That expression's value is the value of the body.
A block body follows `->` directly; elsewhere, a block is written `do { ... }` (see [`lang.expressions`]):

```frost
def hypotenuse_squared = fn a, b -> {
    def a2 = a * a
    def b2 = b * b
    a2 + b2
}

hypotenuse_squared(3, 4)
#= {result: 25}
```

A lambda with a block body ends at its closing `}`.
So an operator or call after the `}` applies to the lambda, not to the body's value:

```frost
fn -> { 1 } + 1
#= {raises: 'Function + Int'}
```

```frost
fn -> { 1 }()
#= {result: 1}
```

### Map bodies

When the braces after `->` hold Map literal syntax, the body is a Map literal; otherwise it is a block body:

```frost
def person = fn -> {name: 'Ada', age: 36}
person()
#= {result: {name: 'Ada', age: 36}}
```

So a lone name in braces is a Map with one shorthand entry ([`lang.types.collections`]).
To give the name's value, write the name alone as the body:

```frost
[
    (fn x -> { x })(5),
    (fn x -> x)(5),
]
#= {result: [{x: 5}, 5]}
```

A Map body is an expression body, so unlike a block body it continues past its `}`.
An operator or call after the `}` is part of the body:

```frost
def merge = fn -> {a: 1} + {b: 2}
merge()
#= {result: {a: 1, b: 2}}
```

### Curried lambdas

A lambda's body may be another lambda.
This lets a function of several arguments take them one call at a time.
Each lambda has its own `fn`:

```frost
def add = fn x -> fn y -> x + y
def add_two = add(2)

[add_two(3), add(10)(1)]
#= {result: [5, 11]}
```

Leaving out the inner `fn` is rejected:

```rejected-frost
def add = fn x -> y -> x + y
```

## Arity

A function's arity is the number of arguments it takes.
A call to a lambda must pass exactly one argument for each parameter.
A discarded parameter still counts.
With a rest parameter, the call must pass at least one argument for each of the other parameters.
Some globals accept a range of argument counts: [`global@reduce`], for example, takes two or three.

A call with any other number of arguments raises an error:

```frost
def f = fn x, y -> x
f(1)
#= {raises: 'expects 2'}
```

```frost
def f = fn x, ...more -> more
f()
#= {raises: 'at least 1'}
```

The check applies to every call, including a global's call of a lambda.
Here [`global@map`] calls a lambda with one argument, but the lambda takes two:

```frost
[1, 2] @ map(fn (x, y) -> x + y)
#= {raises: 'expects 2'}
```

## Named lambdas

A named lambda has a function name between `fn` and its parameters.
Its parameters must then be in parentheses.
Inside the lambda, the function name is bound to the function itself, so the lambda can call itself:

```frost
def fact = fn fact(n) -> if n <= 1: 1 else: n * fact(n - 1)
fact(5)
#= {result: 120}
```

The function name may differ from the name a `def` binds.
It is bound only inside the lambda: after this `def`, `count_down` is bound, but `go` is not.

```frost
def count_down = fn go(n) -> if n == 0: 'done' else: go(n - 1)
count_down(5)
#= {result: 'done'}
```

Without parentheses, a name after `fn` is a parameter: `fn f -> 1` is a lambda with one parameter, `f`.

## Function definitions with `defn`

`defn name(params) -> body` is a statement that defines a function.
It is short for `def name = fn name(params) -> body`.
It binds `name` to a named lambda with the same function name, so the function can call itself:

```frost
defn fib(n) -> if n <= 1: n else: fib(n - 1) + fib(n - 2)

[1, 2, 3, 4, 5, 6] @ map(fib)
#= {result: [1, 1, 2, 3, 5, 8]}
```

A `defn` always has parentheses, even with no parameters: write `defn f() -> 1`, not `defn f -> 1`.
`export defn` exports the function; see [`lang.modules`].

## Recursion

Deep recursion works even when the recursive call is not a tail call (see "Tail calls", below):

```frost
defn sum_to(n) -> if n == 0: 0 else: n + sum_to(n - 1)

sum_to(10000)
#= {result: 50005000}
```

A plain lambda cannot call itself through the name its `def` binds.
That name is not yet bound while the `def`'s value is evaluated (see [`lang.bindings`]), so this is rejected:

```rejected-frost
def fact = fn n -> if n <= 1: 1 else: n * fact(n - 1)
```

Write `defn fact(n) -> ...`, or `def fact = fn fact(n) -> ...`.

For the same reason, two `defn`s cannot call each other by name: the first cannot see the second.
For mutual recursion, pass the functions to each other, or build them with [`global@mutual`].
Here each function takes the other as an argument:

```frost
defn is_even(n, other) -> if n == 0: true else: other(n - 1, is_even)

defn is_odd(n, other) -> if n == 0: false else: other(n - 1, is_odd)

[
    is_even(10, is_odd),
    is_odd(7, is_even),
    is_even(7, is_odd),
]
#= {result: [true, true, false]}
```

### Tail calls

Each running call has a frame, which lasts until the call returns.
A tail call is a call in tail position: it is the last thing its function does, and its value becomes the function's value.
A tail call to a function made by a lambda (with `fn`, `defn`, or `$(...)`) replaces the caller's frame instead of adding a new one.
So tail recursion runs at any depth:

```frost
defn count(n, total) -> if n == 0: total else: count(n - 1, total + n)

count(100000, 0)
#= {result: 5000050000}
```

A lambda's expression body is in tail position, and so is the last expression of its block body.
Inside an expression in tail position, these are in tail position too:

- each branch of an `if`, `elif`, or `else`;
- each arm's result in a `match`, guarded or not;
- the last expression of a `do` block;
- the right operand of `and` or `or`;
- a threaded call, `x @ f()`.

Nothing else is in tail position.

In tail position, a [`global@call`] such as `call(f, args)` treats the caller's frame just as a direct tail call of `f` would.
Whether a tail call to any other global replaces the caller's frame is unspecified.

An error's trace, which [`global@try_call`] gives, leaves out the frames that tail calls replaced.

## Captures and closures

A lambda captures the bindings it uses from the scopes around it.
A function together with what it captured is a closure.

```frost
defn make_adder(n) -> fn x -> x + n

def add_five = make_adder(5)
add_five(3)
#= {result: 8}
```

Captures are lexical: a lambda sees the bindings visible where it is written, not the bindings of whatever calls it.

```frost
def greeting = 'hello'
def greet = fn -> greeting

do {
    def greeting = 'goodbye'
    [greeting, greet()]
}
#= {result: ['goodbye', 'hello']}
```

A lambda captures each binding's value when the lambda is evaluated.
Values never change and bindings are never reassigned (see [`lang.overview`]), so a closure's captures never change either.
Each evaluation of a lambda captures its own values:

```frost
def adders = [1, 2, 3] @ map(fn n -> fn x -> x + n)

adders @ map(fn add -> add(10))
#= {result: [11, 12, 13]}
```

A lambda can capture only names bound before it; see [`lang.bindings`].

## Function values

A function is a value like any other.
It may be bound, passed as an argument, returned by a call, and kept in an Array or Map.

Two functions are equal only if they are the same function (see [`lang.operators`]).
A function cannot be ordered ([`lang.operators`]) or be a Map key ([`lang.types.collections`]).

### Globals for functions

These globals work with functions and their arguments:

| Global | Does |
|---|---|
| [`global@call`] | calls a function with an Array of arguments |
| [`global@curry`] | fixes a function's first arguments |
| [`global@bcurry`] | fixes a function's last arguments |
| [`global@compose`] | chains functions, each called with the value of the one before |
| [`global@const`] | makes a function that gives one value, whatever its arguments |
| [`global@tap`] | calls a function on a value for its effect, and gives the value back |
| [`global@inv`] | makes a function that applies `not` to another function's result |
| [`global@spread`] | makes a function of an Array from a function of several arguments |
| [`global@collect`] | gathers its arguments into an Array |
| [`global@rev_args`] | makes a function that takes another's arguments in reverse order |
| [`global@and_then`] | calls a function on a value unless it is `null` |
| [`global@or_else`] | calls a function in place of a `null` value |
| [`global@mutual`] | builds functions that call each other |

## Abbreviated lambdas

An abbreviated lambda, `$(expr)`, is a short lambda.
Its parameters are placeholders in its body:

```frost
[1, 2, 3] @ map($($ * 2))
#= {result: [2, 4, 6]}
```

| Placeholder | Means |
|---|---|
| `$` | the first argument |
| `$1` to `$9` | the argument at that position; `$1` is the same as `$` |
| `$$` | the arguments after the highest other placeholder, as an Array (like a rest parameter) |

```frost
[
    $($ + $1)(5),
    $($2 - $1)(1, 10),
    $([$1, $$])(1, 2, 3),
    $($$)(),
]
#= {result: [10, 9, [1, [2, 3]], []]}
```

An abbreviated lambda has no function name, so it cannot call itself by name.

### Abbreviated lambda syntax

The body is one expression.
For statements, use a `do` block in the body (see [`lang.expressions`]).

The placeholders are exactly those in the table, so `$0` and `$10` are rejected.
A placeholder is not a prefix on a name: `$x` reads as the placeholder `$` followed by the name `x`, so `$($x)` is rejected.

### Arity of abbreviated lambdas

An abbreviated lambda takes as many arguments as its highest placeholder, counting any gaps.
So `$($3)` takes three arguments, as `fn _, _, c -> c` would, and `$(42)` takes none.
With `$$`, it also accepts any number more.

```frost
$($3)(1, 2)
#= {raises: 'expects 3'}
```

Every placeholder written in the body counts, even one in a branch that never runs:

```frost
$(if true: $1 else: $2)(1)
#= {raises: 'expects 2'}
```

### Nesting

To nest functions, write the outer one as a `fn` lambda; the inner one may be abbreviated:

```frost
def scale_all = fn factor -> $($ * factor)

[1, 2] @ map(scale_all(3))
#= {result: [3, 6]}
```

An abbreviated lambda cannot contain another, even inside a `fn` lambda in its body, so `$($($1))` is rejected.
Inside an abbreviated lambda, `$(10)` reads as a nested abbreviated lambda (rejected), not as calling the first argument with `10`.
To call the argument, write `$1(10)`:

```frost
$($1(10))(fn x -> x + 1)
#= {result: 11}
```

A `fn` lambda inside an abbreviated lambda may read the abbreviated lambda's placeholders.
This works, but the compiler advises writing the outer function as a `fn` lambda instead.

### Where placeholders may appear

Placeholders exist only inside an abbreviated lambda.
A placeholder anywhere else is rejected, even in the body of a `fn` lambda:

```rejected-frost
fn x -> $ * 2
```

Write `$($ * 2)`, or use the parameter's name: `fn x -> x * 2`.

A placeholder is never a name being bound: not a `def` or `defn` name, a parameter, or a name bound by a pattern.
It is never a field name (`x.$1`) or a name key in a Map literal (`{$: 1}`).
In a pattern, it may be a value pattern or a computed key (see [`lang.patterns`]):

```frost
def same_as_first = $(match $2 { ($1) => 'same', _ => 'different' })
def lookup = $(do {
    def {[$1]: found} = $2
    found
})

[
    same_as_first(1, 1),
    same_as_first(1, 2),
    lookup('a', {a: 7}),
]
#= {result: ['same', 'different', 7]}
```
