# Functions

A function is a value that runs code when it is called.
A lambda (`fn x -> ...`) makes a function.
`defn` defines one under a name.
An abbreviated lambda (`$(...)`) makes a short one, with placeholders for its parameters.
A lambda captures the bindings it uses from where it is written.

## Lambdas

A lambda is an expression that makes a function.
It is written `fn`, then the parameters, then `->`, then the body.
Calling the function runs the body, and the body's value is the value of the call:

```frost
def add = fn x, y -> x + y
add(2, 3)
#= {result: 5}
```

Each call runs the body again, with the parameters bound to the arguments in order:

```frost
def pair = fn first, second -> [second, first]
[pair('a', 'b'), pair(1, 2)]
#= {result: [['b', 'a'], [2, 1]]}
```

Making a function does not run its body.
The body runs only when the function is called:

```frost
def never = fn -> error('never called')
is_function(never)
#= {result: true}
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

```frost
[
    (fn -> 1)(),
    (fn () -> 2)(),
    (fn x -> x)(3),
    (fn (x, y) -> y)(0, 4),
]
#= {result: [1, 2, 3, 4]}
```

A name between `fn` and the parentheses, as in `fn name(x, y) -> body`, makes a named lambda (see "Named lambdas", below).

A call's value is always the value of the body.
There is no `return` statement, so this is rejected:

```rejected-frost
defn f(x) -> {
    return x + 1
}
```

Write the value as the body, or as the last expression of a block body: `defn f(x) -> x + 1`.

Lambda syntax from other languages, such as `x => x + 1` or `lambda x: x + 1`, is also rejected.
Write `fn x -> x + 1`.

For how calls are written and evaluated, see [`lang.expressions`].

## Parameters

Parameters are names, separated by commas: `fn x, y -> ...`, not `fn x y -> ...`.
A parameter may also be the discard `_`.
A discarded parameter takes its argument and ignores it, and cannot be read:

```frost
def second = fn _, y -> y
second(1, 2)
#= {result: 2}
```

Without parentheses, the parameters must be on one line, with no trailing comma.
Inside parentheses, they may be split across lines, and a trailing comma is allowed ([`lang.lexical`]):

```frost
def f = fn (
    first,
    second,
) -> first - second
f(5, 2)
#= {result: 3}
```

A name may appear only once in a lambda's parameters, so `fn x, x -> x` is rejected.
This includes a rest parameter and a named lambda's function name (both below).
The discard `_` may appear any number of times:

```frost
[
    (fn _, _ -> 1)(1, 2),
    (fn _, _, ..._ -> 2)(1, 2, 3),
]
#= {result: [1, 2]}
```

A parameter shadows a binding of the same name outside the lambda; see [`lang.bindings`].

A parameter is only a name or `_`.
It cannot be a pattern, and it has no default value or type annotation:

```rejected-frost
fn [a, b] -> a + b
fn x = 1 -> x
fn x: Int -> x
```

To destructure an argument or match on it, use `def` or `match` in the body (see [`lang.patterns`]):

```frost
def sum_pair = fn pair -> {
    def [a, b] = pair
    a + b
}
sum_pair([3, 4])
#= {result: 7}
```

For optional settings, a function may take a Map and destructure it with an optional key (see [`lang.patterns`]).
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
The Array is empty when there are none.
Each extra argument becomes one element, unchanged: a `null` is kept, and an Array is not spread out.

```frost
def f = fn first, ...others -> [first, others]

[
    f(1),
    f(1, 2, 3),
    f(1, null, [2, 3]),
]
#= {result: [[1, []], [1, [2, 3]], [1, [null, [2, 3]]]]}
```

`..._` accepts any number of extra arguments and ignores them:

```frost
def ignore = fn ..._ -> 'ignored'
[ignore(), ignore(1, 2, 3)]
#= {result: ['ignored', 'ignored']}
```

A lambda has at most one rest parameter.
It must come last, with no comma after it, even in parentheses.
The `...` goes before the name, not after it.

A call has no spread syntax, so `f(...rest)` is rejected (see [`lang.expressions`]).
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

An expression body is one expression.
It extends as far to the right as it can.
So in `fn x -> x + 1`, `fn x -> x == 1`, or `fn x -> x @ inc()`, everything after `->` is the body; nothing is applied to the lambda:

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
The `->` may also start a line (see [`lang.lexical`]):

```frost
def f = fn x ->
    x * 2

def g = fn (x)
    -> x + 1

[f(4), g(4)]
#= {result: [8, 5]}
```

A `;` ends an expression body ([`lang.lexical`]).
Here `f(3)` is not part of the body:

```frost
def f = fn x -> x * 2; f(3)
#= {result: 6}
```

An expression body cannot be a definition, such as `def x = 1`.
For statements, use a block body.

### Block bodies

A block body is a list of statements in braces, ending with an expression.
The statements are separated by line breaks or `;`.
The value of the last expression is the value of the body.
A block elsewhere in an expression is written `do { ... }` (see [`lang.expressions`]), but a block body needs no `do`:

```frost
def hypotenuse_squared = fn a, b -> {
    def a2 = a * a
    def b2 = b * b
    a2 + b2
}

hypotenuse_squared(3, 4)
#= {result: 25}
```

A block body must end with an expression, not with a `def` or `defn`.
It cannot hold an `export`, since exports are allowed only at the top level (see [`lang.modules`]).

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

For how a line break after the `}` is read, see [`lang.lexical`].

### Map bodies

A lambda can give a Map literal directly as its body:

```frost
def person = fn -> {name: 'Ada', age: 36}
person()
#= {result: {name: 'Ada', age: 36}}
```

Braces after `->` are a Map when they are empty, or when they begin with a name followed by `:`, `,`, or `}`.
They are also a Map when they begin with a computed key, `[...]`, followed by `:`.
Anything else in braces is a block.

```frost
def name = 'Ada'
def k = 'id'

[
    (fn -> {})(),
    (fn -> {name})(),
    (fn -> {name, age: 36})(),
    (fn -> {[k]: 7})(),
]
#= {result: [{}, {name: 'Ada'}, {name: 'Ada', age: 36}, {id: 7}]}
```

So a lone name in braces is a Map with one entry, not a block that gives the name's value.
To give the value, write the name alone as the body, or use `do`.
Here the first lambda gives a Map, and the other two give the value:

```frost
[
    (fn x -> { x })(5),
    (fn x -> x)(5),
    (fn x -> do { x })(5),
]
#= {result: [{x: 5}, 5, 5]}
```

Braces that begin with `[...]` are a Map only when `:` follows the `]`.
Otherwise they are a block, so `{[k]}` is a block whose value is the Array `[k]`:

```frost
def k = 'a'

[
    (fn -> {[k]: 1})(),
    (fn -> {[k]})(),
    (fn -> {[1, 2]})(),
]
#= {result: [{a: 1}, ['a'], [1, 2]]}
```

A Map body is an expression body, so unlike a block body it continues past its `}`.
An operator or call after the `}` is part of the body:

```frost
def merge = fn -> {a: 1} + {b: 2}
merge()
#= {result: {a: 1, b: 2}}
```

Map literals are covered on [`lang.types.collections`].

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

Write `fn x -> fn y -> x + y`.

## Arity

A function's arity is the number of arguments it takes.
A call to a lambda must pass exactly one argument for each parameter.
A discarded parameter still counts.
With a rest parameter, the call must pass at least one argument for each of the other parameters.
Some globals accept a range of argument counts: [`global@reduce`], for example, takes two or three.
Each global's entry lists what it accepts.

A call with any other number of arguments raises an error (see [`lang.errors`]):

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

The arity is checked after the arguments are evaluated (see [`lang.expressions`]), and before the body runs:

```frost
def f = fn x -> {
    print('running')
    x
}

f(print('argument'), 2)
#= {raises: 'expects 1', printed: ['argument']}
```

The check is the same for every function and every call.
It applies to a global such as [`global@len`], to a lambda called by a global such as [`global@map`], and to a call made through [`global@call`].
Here `map` calls a lambda with one argument, but the lambda takes two:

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

Each time a named lambda is evaluated, it makes a new function.
Inside it, the function name refers to that new function:

```frost
def make = fn -> fn me() -> me

def a = make()
def b = make()

[a() == a, a() == b]
#= {result: [true, false]}
```

Without parentheses, a name after `fn` is a parameter: `fn f -> 1` is a lambda with one parameter, `f`.

The function name cannot be `_`.
For a lambda without a function name, write `fn (...) -> ...`.
The parameters of a named lambda may be discards, as in any lambda.

## Function definitions with `defn`

`defn name(params) -> body` is a statement that defines a function.
It is short for `def name = fn name(params) -> body`.
It binds `name` to a named lambda with the same function name, so the function can call itself:

```frost
defn fib(n) -> if n <= 1: n else: fib(n - 1) + fib(n - 2)

[1, 2, 3, 4, 5, 6] @ map(fib)
#= {result: [1, 1, 2, 3, 5, 8]}
```

A `defn` takes the same parameters as a lambda, and any kind of body:

```frost
defn first(a, _) -> a

defn drop_first(_, ...others) -> others

defn shape(x) -> {
    def doubled = x * 2
    {x, doubled}
}

[first(1, 2), drop_first(1, 2, 3), shape(4)]
#= {result: [1, [2, 3], {x: 4, doubled: 8}]}
```

A `defn` may appear wherever a `def` may: at the top level, in a `do` block (including one in an `if` branch), and in a lambda's block body.
Here one is in a block body:

```frost
defn outer(x) -> {
    defn inner(y) -> y * 2

    inner(x) + 1
}

outer(3)
#= {result: 7}
```

A `defn` always has a function name and parentheses, even with no parameters: write `defn f() -> 1`, not `defn f -> 1`.
The name cannot be `_` or a keyword.
The body always follows `->`.
There is no `function` keyword and no return type annotation.

A `defn` is a statement, not an expression ([`lang.overview`]).
`export defn` exports the function; see [`lang.modules`].
Like a `def`, a `defn` name cannot be bound again in the same scope; see [`lang.bindings`].

## Recursion

A function calls itself by its function name: the name of a named lambda, or of a `defn`.
Deep recursion works even when the recursive call is not a tail call (see "Tail calls", below):

```frost
defn sum_to(n) -> if n == 0: 0 else: n + sum_to(n - 1)

sum_to(10000)
#= {result: 50005000}
```

A plain lambda cannot call itself through the name its `def` binds.
That name is not yet bound while the `def`'s value is evaluated (see [`lang.bindings`]).
An abbreviated lambda cannot either.
So this is rejected:

```rejected-frost
def fact = fn n -> if n <= 1: 1 else: n * fact(n - 1)
```

Write `defn fact(n) -> ...`, or `def fact = fn fact(n) -> ...`.

A name is bound only from its definition on ([`lang.bindings`]).
So two `defn`s cannot call each other by name: the first cannot see the second.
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

A `defn` that is used only by its own recursive calls still counts as unused, and gets a warning (see [`lang.errors`]).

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

An immediately called lambda, `(fn -> ...)()`, in tail position is a tail call like any other call.
With [`global@call`], `call(f, args)` in tail position is a tail call, and so is its call of `f`.
So it treats the caller's frame just as a direct tail call of `f` would.

Nothing else is in tail position.
In particular, these never are:

- a statement before the last;
- a `def`'s value;
- an `if` or `elif` condition;
- the value being matched;
- a guard;
- an operand of an arithmetic, comparison, or prefix operator;
- the left operand of `and` or `or`;
- a threaded value;
- a callee;
- an argument;
- an element of an Array literal;
- a key or value in a Map literal;
- an interpolation in a format String.

A tail call may pass a different number of arguments than its caller took.
It may call any function, a global as well as a lambda.
Whether a tail call to a global other than `call` replaces the caller's frame is unspecified.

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

So a function cannot read a name that is bound only inside its caller.
In the function, that name is not defined.

A lambda captures each binding's value at the moment the lambda is evaluated.
Values never change and bindings are never reassigned (see [`lang.overview`]), so a closure's captures never change either ([`lang.types`]).
Each evaluation of a lambda captures its own values, so closures kept in an Array or Map each keep their own:

```frost
def adders = [1, 2, 3] @ map(fn n -> fn x -> x + n)

adders @ map(fn add -> add(10))
#= {result: [11, 12, 13]}
```

Captures pass through nested lambdas, to any depth:

```frost
def add3 = fn a -> fn b -> fn c -> a + b + c
add3(1)(2)(3)
#= {result: 6}
```

A lambda can capture only names bound before it.
For which names those are, including bindings from a block that has ended, see [`lang.bindings`].

## Function values

A function is a value like any other.
It may be bound, passed as an argument, returned by a call, and kept in an Array or Map.
For calling one, see [`lang.expressions`].
A function never changes its arguments (see [`lang.types`]).

A function is [truthy](frost:lang.expressions).
Two functions are equal only if they are the same function (see [`lang.operators`]).
[`global@to_string`] turns a function into a String.

A function cannot be ordered or used in arithmetic ([`lang.operators`]).
It cannot be a Map key or be indexed ([`lang.types.collections`]), and it has no fields to read ([`lang.expressions`]).
Each of these raises an error.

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

An abbreviated lambda captures bindings like any lambda.
It has no function name, so it cannot call itself through the name its `def` binds.
Inside a named lambda or `defn`, it can call the outer function by its function name:

```frost
defn tree_sum(t) ->
    if is_array(t): t @ reduce(0, $($1 + tree_sum($2)))
    else: t

tree_sum([1, [2, 3], [[4]]])
#= {result: 10}
```

### Abbreviated lambda syntax

The body is one expression, and it may span lines:

```frost
def f = $(
    $1 * 10 +
    $2
)
f(4, 2)
#= {result: 42}
```

For statements, use a `do` block in the body (see [`lang.expressions`]).
A `;` cannot separate two expressions in the body.

The `$` must touch its `(`: `$ (x)` is not an abbreviated lambda.
The body cannot be empty, so `$()` is rejected.

The placeholders are exactly `$`, `$1` to `$9`, and `$$`; `$0` and `$10` are rejected.
A placeholder is not a prefix on a name: `$x` reads as the placeholder `$` followed by the name `x`, so `$($x)` is rejected.

Braces that begin the body are always a Map literal, never a block.
For a block, use `do`.

```frost
def x = 5

[
    $({})(),
    $({x})(),
    $({[$]: 1})('k'),
]
#= {result: [{}, {x: 5}, {k: 1}]}
```

A `$` inside a format String's interpolation is a placeholder; a `$` in its literal text is not (see [`lang.types.text`]):

```frost
[
    $($'${$} items')(3),
    $($'costs $5')(),
]
#= {result: ['3 items', 'costs $5']}
```

### Arity of abbreviated lambdas

An abbreviated lambda takes as many arguments as its highest placeholder, counting any gaps.
So `$($3)` takes three arguments, as `fn _, _, c -> c` would.
With `$$`, it also accepts any number more.

```frost
$($3)(1, 2)
#= {raises: 'expects 3'}
```

Every placeholder written in the body counts.
This includes one in a branch that never runs, in an operand that `and` or `or` skips, and in a value pattern ([`lang.patterns`]):

```frost
$(if true: $1 else: $2)(1)
#= {raises: 'expects 2'}
```

An abbreviated lambda without placeholders takes no arguments.
Its body runs only when it is called:

```frost
def later = $(error('not yet'))
def answer = $(42)

[is_function(later), answer()]
#= {result: [true, 42]}
```

### Nesting

To nest functions, write the outer one as a `fn` lambda.
The inner one may be abbreviated:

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

Abbreviated lambdas side by side are independent:

```frost
[$($ + 1), $($ * 2)] @ map(fn f -> f(5))
#= {result: [6, 10]}
```

A `fn` lambda inside an abbreviated lambda may read the abbreviated lambda's placeholders.
This works, but the compiler advises writing the outer function as a `fn` lambda instead (see [`lang.errors`]).

### Where placeholders may appear

Placeholders exist only inside an abbreviated lambda.
A placeholder anywhere else is rejected, even in the body of a `fn` lambda:

```rejected-frost
fn x -> $ * 2
```

Write `$($ * 2)`, or use the parameter's name: `fn x -> x * 2`.

A placeholder is never bound by a definition.
It cannot be a `def` or `defn` name, a parameter, a rest parameter, a match binding or rest binding, an `as` name, or a shorthand Map key in a pattern.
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
