# Functions

A function is a value that runs code when it is called.
A lambda (`fn x -> ...`) makes a function.
`defn` defines one under a name.
An abbreviated lambda (`$(...)`) makes a short one, with placeholders for its parameters.
A lambda captures the bindings it uses from where it is written.

## Lambdas

A lambda is an expression: `fn`, its parameters, `->`, and a body.
Evaluating it makes a function.
Calling the function runs the body, and the body's value is the call's value.

```frost
def add = fn x, y -> x + y
add(2, 3)
#= {result: 5}
```

The parameters may be bare or in parentheses.
A lambda without parameters is written `fn -> ...` or `fn () -> ...`.

| Form | Parameters |
|---|---|
| `fn -> body` | none |
| `fn x -> body` | one |
| `fn x, y -> body` | two or more, separated by commas |
| `fn (x, y) -> body` | the same, in parentheses |
| `fn () -> body` | none, in parentheses |
| `fn name(x, y) -> body` | a named lambda (see below) |

```frost
[(fn -> 1)(), (fn () -> 2)(), (fn x -> x)(3), (fn (x, y) -> y)(0, 4)]
#= {result: [1, 2, 3, 4]}
```

A lambda missing its `->` or its body is rejected: `fn x x` with "expected `->`, but found `x`", and `fn x ->` with nothing after it with "expected an expression".

Defining a lambda does not run its body:

```frost
def never = fn -> error('never called')
is_function(never)
#= {result: true}
```

Each call runs the body afresh, with the parameters bound to the call's arguments by position:

```frost
def pair = fn first, second -> [second, first]
[pair('a', 'b'), pair(1, 2)]
#= {result: [['b', 'a'], [2, 1]]}
```

There is no `return`:

```rejected-frost
defn f(x) -> {
    return x + 1
}
```

This is rejected, with the help "Frost has no `return`; a function's value is its last expression".

How a call is written and evaluated is on [`lang.expressions`].

## Parameters

A parameter is a name or the discard `_`.
A discarded parameter takes its argument and ignores it; it cannot be read.

```frost
def second = fn _, y -> y
second(1, 2)
#= {result: 2}
```

A parameter is never a pattern, a default value, or a type annotation:

```rejected-frost
fn [a, b] -> a + b
fn x = 1 -> x
fn x: Int -> x
```

These are rejected, with the help lines "to destructure an argument, use `def` in the body", "Frost parameters have no default values", and "Frost parameters have no type annotations".

To destructure an argument or match on it, use `def` or `match` in the body (see [`lang.patterns`]):

```frost
def sum_pair = fn pair -> {
    def [a, b] = pair
    a + b
}
sum_pair([3, 4])
#= {result: 7}
```

For an optional argument, a function may take a Map and destructure it with an optional key (see [`lang.patterns`]):

```frost
defn greet(name, options) -> {
    def {greeting?} = options
    $'${greeting or "hello"}, ${name}'
}
[greet('Ada', {}), greet('Ada', {greeting: 'hi'})]
#= {result: ['hello, Ada', 'hi, Ada']}
```

Parameters are separated by commas.
A trailing comma is permitted only in parentheses ([`lang.lexical`]).
Parentheses also let the parameters span lines:

```frost
def f = fn (
    first,
    second,
) -> first - second
f(5, 2)
#= {result: 3}
```

```rejected-frost
fn x y -> x
```

This is rejected, with the help "separate parameters with `,`, like `fn x, y -> ...`".

A name may appear only once among a lambda's parameters, its rest parameter, and its function name.
`fn x, x -> x` is rejected with "`x` is already bound".
The discard `_` may appear any number of times:

```frost
[(fn _, _ -> 1)(1, 2), (fn _, _, ..._ -> 2)(1, 2, 3)]
#= {result: [1, 2]}
```

A parameter shadows a binding of the same name outside the lambda; see [`lang.bindings`].

### Rest parameters

A rest parameter, `...name`, collects the arguments past the other parameters into an Array.
The Array is empty when there are none.
A `null` argument is kept, and an Array argument stays whole, as one element.

```frost
def f = fn first, ...rest -> [first, rest]
[f(1), f(1, 2, 3), f(1, null, [2, 3])]
#= {result: [[1, []], [1, [2, 3]], [1, [null, [2, 3]]]]}
```

A lambda has at most one rest parameter.
It comes last, with no comma after it, even in parentheses.

```rejected-frost
fn ...rest, x -> x
fn rest... -> rest
fn (x, ...rest,) -> rest
```

These are rejected, with the help lines "a `...rest` binding comes last, with nothing after it" and "a `...rest` binding follows a comma, as in `a, ...rest`".

`..._` accepts any number of extra arguments and discards them:

```frost
def ignore = fn ..._ -> 'ignored'
[ignore(), ignore(1, 2, 3)]
#= {result: ['ignored', 'ignored']}
```

A call has no spread, so `f(...rest)` is rejected (see [`lang.expressions`]).
To pass a rest parameter's elements on as arguments, use [`global@call`]:

```frost
defn total(...xs) -> reduce(xs, 0, fn acc, x -> acc + x)
defn total_after_first(_, ...rest) -> call(total, rest)
total_after_first(100, 1, 2, 3)
#= {result: 6}
```

## Bodies

A body is an expression, a block in braces, or a Map literal in braces.

### Expression bodies

An expression body extends as far right as it can.
A trailing call, operator, comparison, or `@` belongs to the body, not to the lambda:

```frost
defn inc(x) -> x + 1
def f = fn x -> x @ inc()
def is_one = fn x -> x == 1
[f(1), is_one(1)]
#= {result: [2, true]}
```

To apply something to the lambda itself, wrap the lambda in parentheses: `(fn x -> x)(5)` calls it, and `fn x -> x(5)` is a lambda that calls its argument.

The body may begin on the line after `->`.
The `->` may itself begin a line (see [`lang.lexical`]):

```frost
def f = fn x ->
    x * 2
def g = fn (x)
    -> x + 1
[f(4), g(4)]
#= {result: [8, 5]}
```

A `;` ends an expression body ([`lang.lexical`]).

An expression body cannot be a definition: `fn -> def x = 1` is rejected with the help "a function body with statements goes in braces: `-> { ... }`".

### Block bodies

A block body is statements in braces, separated by line breaks or `;`, ending in the expression that is the body's value.
It needs no `do`.

```frost
def hypotenuse_squared = fn a, b -> {
    def a2 = a * a
    def b2 = b * b
    a2 + b2
}
hypotenuse_squared(3, 4)
#= {result: 25}
```

A block body must end with an expression.
One ending in a `def` or `defn` is rejected with "lambda block body must end with an expression, not a definition".
A block body cannot hold an `export`, which is only allowed at the top level (see [`lang.modules`]).

A lambda with a block body ends at its closing `}` (see [`lang.lexical`] for a continuation line after it).
An operator or call after the `}` applies to the lambda, not to the body's value:

```frost
fn -> { 1 } + 1
#= {raises: ['Cannot add', 'Function + Int']}
```

```frost
fn -> { 1 }()
#= {result: 1}
```

### Map bodies

Braces after `->` hold a Map literal, not a block, when they read as one: `{}`, `{a: 1}`, `{a, b}`, and `{[k]: v}` are each a Map.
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

A lone name in braces is a Map of one shorthand entry, not a block giving the name's value.
To give the value, write the name as the body, or use `do`:

```frost
[(fn x -> { x })(5), (fn x -> x)(5), (fn x -> do { x })(5)]
#= {result: [{x: 5}, 5, 5]}
```

Braces beginning with `[` are a Map when they read as one, with a computed key first, and a block otherwise:

```frost
def k = 'a'
[(fn -> {[k]: 1})(), (fn -> {[k]})(), (fn -> {[1, 2]})()]
#= {result: [{a: 1}, ['a'], [1, 2]]}
```

A Map body is an expression body, so unlike a block body it extends past its `}`.
An operator or call after the `}` belongs to the body:

```frost
def merge = fn -> {a: 1} + {b: 2}
merge()
#= {result: {a: 1, b: 2}}
```

Map literals are on [`lang.types.collections`].

### Curried lambdas

A lambda's body may be another lambda, so a function of several arguments can take them one call at a time.
Each lambda takes its own `fn`:

```frost
def add = fn x -> fn y -> x + y
def add_two = add(2)
[add_two(3), add(10)(1)]
#= {result: [5, 11]}
```

```rejected-frost
def add = fn x -> y -> x + y
```

This is rejected, with the help "each lambda takes its own `fn`: `fn x -> fn y -> ...`".

## Arity

A function's arity is how many arguments it takes.
A call to a lambda must pass exactly as many arguments as it has parameters.
A discarded parameter still counts.
A global may accept a range of counts, as [`global@reduce`] takes two or three; its entry gives them.
A function with a rest parameter takes at least as many arguments as its other parameters.
Any other count raises an error, which names the function (see [`lang.errors`]):

```frost
def f = fn x, y -> x
f(1)
#= {raises: 'Function f expects 2 arguments, but was called with 1'}
```

```frost
def f = fn x, ...rest -> rest
f()
#= {raises: 'Function f expects at least 1 argument, but was called with 0'}
```

The arity is checked after the arguments are evaluated (see [`lang.expressions`]) and before the body runs:

```frost
def f = fn x -> {
    print('running')
    x
}
f(print('argument'), 2)
#= {raises: 'expects 1 argument', printed: ['argument']}
```

The check is the same for every function and every call: a global such as [`global@len`], a lambda called by a global such as [`global@map`], and a call made through [`global@call`].

```frost
map([1, 2], fn x, y -> x + y)
#= {raises: 'expects 2 arguments, but was called with 1'}
```

## Named lambdas

A named lambda has a function name between `fn` and its parameters, which must be in parentheses.
The function name is bound only inside the lambda, to the function itself, so the lambda can call itself:

```frost
def fact = fn fact(n) -> if n <= 1: 1 else: n * fact(n - 1)
fact(5)
#= {result: 120}
```

The function name may differ from the name a `def` binds:

```frost
def count_down = fn go(n) -> if n == 0: 'done' else: go(n - 1)
count_down(5)
#= {result: 'done'}
```

```rejected-frost
def count_down = fn go(n) -> if n == 0: 'done' else: go(n - 1)
go(5)
```

This is rejected with "`go` is not defined".

Inside the lambda, the function name is the function being called.
Each evaluation of the lambda makes its own:

```frost
def make = fn _ -> fn me() -> me
def a = make(1)
def b = make(2)
[a() == a, a()()() == a, a() == b]
#= {result: [true, true, false]}
```

Without parentheses, a name after `fn` is a parameter: `fn f -> 1` is a lambda of one parameter, `f`.
`fn f x -> x` is rejected with "expected `->`, but found `x`".

The function name cannot be `_`.
`fn _(n) -> n` is rejected with "a named lambda requires a function name, not `_`", and the help "for an unnamed lambda, write `fn (...) -> ...`".
Its parameters may be discards, as any lambda's may.

## Function definitions with `defn`

`defn name(params) -> body` is a statement, short for `def name = fn name(params) -> body`.
It binds `name` to a named lambda of the same function name, so the function can call itself.

```frost
defn fib(n) -> if n <= 1: n else: fib(n - 1) + fib(n - 2)
map([1, 2, 3, 4, 5, 6], fib)
#= {result: [1, 1, 2, 3, 5, 8]}
```

A `defn` takes every parameter form a lambda takes, and any body:

```frost
defn first(a, _) -> a
defn rest_of(_, ...rest) -> rest
defn shape(x) -> {
    def doubled = x * 2
    {x, doubled}
}
[first(1, 2), rest_of(1, 2, 3), shape(4)]
#= {result: [1, [2, 3], {x: 4, doubled: 8}]}
```

A `defn` requires a function name and parentheses, even for no parameters: `defn f -> 1` is rejected with "expected `(`, but found `->`".
The name cannot be `_` ("`defn` requires a function name, not `_`") or a keyword.

A `defn` stands wherever a `def` may: at the top level, in a `do` block (an `if` branch's included), and in a lambda's block body.

```frost
defn outer(x) -> {
    defn inner(y) -> y * 2
    inner(x) + 1
}
outer(3)
#= {result: 7}
```

A `defn` is a statement, not an expression ([`lang.overview`]).

`export defn` exports the function; see [`lang.modules`].
A `defn` binds its name like a `def`, so the name cannot be bound again in the same scope; see [`lang.bindings`].

## Function syntax from other languages

Other languages' function syntax is rejected, each with a help line toward the Frost form:

| Written | Help |
|---|---|
| `x => x + 1`, `(a, b) => a + b`, `\x -> x + 1`, `\|x\| x + 1`, `lambda x: x + 1`, `{ x -> x + 1 }` | a lambda is written `fn x -> ...` |
| `() => 1` | a lambda without parameters is written `fn -> ...` |
| `fn x => x` | a lambda's arrow is `->`: `fn x -> ...` |
| `fn x: x + 1` | a lambda is written `fn x -> ...` |
| `function add(a, b) { ... }`, `func`, `fun` | Frost has no `function` (naming the word written); define a function with `defn add(...) -> ...` |
| `defn f(x) { x }` | add `->` before the body: `-> { ... }` |
| `defn f(x) = x`, `defn f(x): x` | a function body follows `->`, not `=` (or `:`) |
| `defn f(x) -> Int { x }`, `defn f(x): Int -> x` | Frost has no return types; a function body follows `->` |

## Recursion

A function calls itself by its function name: a named lambda's, or a `defn`'s.
A plain lambda cannot call itself through the name its `def` binds, since that name is not yet bound in the `def`'s own value (see [`lang.bindings`]).
Neither can an abbreviated lambda.

```rejected-frost
def fact = fn n -> if n <= 1: 1 else: n * fact(n - 1)
```

This is rejected with "`fact` is not defined".
Write `defn fact(n) -> ...`, or `def fact = fn fact(n) -> ...`.

Since a name is bound only from its definition on ([`lang.bindings`]), two `defn`s cannot call each other by name: the first cannot see the second.
For mutual recursion, pass the functions to each other, or build them with [`global@mutual`]:

```frost
defn is_even(n, other) -> if n == 0: true else: other(n - 1, is_even)
defn is_odd(n, other) -> if n == 0: false else: other(n - 1, is_odd)
[is_even(10, is_odd), is_odd(7, is_even), is_even(7, is_odd)]
#= {result: [true, true, false]}
```

A function that calls itself directly runs deep, in tail position or not:

```frost
defn sum_to(n) -> if n == 0: 0 else: n + sum_to(n - 1)
sum_to(10000)
#= {result: 50005000}
```

A `defn` read only by its own recursive calls is warned of as unused (see [`lang.errors`]).

### Tail calls

Each call in progress has a frame, from when it starts until it returns.
A call in tail position is a tail call: it is the last thing its function does, and its value is the function's value.
A tail call to a function made by a lambda (with `fn`, `defn`, or `$(...)`) replaces the calling function's frame instead of adding one, so tail recursion runs at any depth.

```frost
defn count(n, total) -> if n == 0: total else: count(n - 1, total + n)
count(100000, 0)
#= {result: 5000050000}
```

A lambda's expression body is in tail position, as is the last expression of its block body.
Within an expression in tail position, these are in tail position too:

- each branch of an `if`, `elif`, or `else`;
- each arm's result in a `match`, guarded or not;
- the last expression of a `do` block;
- the right operand of `and` or `or`;
- a threaded call, `x @ f()`.

An immediately invoked lambda, `(fn -> ...)()`, in tail position is a tail call like any other call.
A call through [`global@call`] in tail position is a tail call, and so is the call `call` makes.

Nothing else is in tail position.
In particular, these never are:

- a statement before the last;
- a `def`'s value;
- a condition;
- the value being matched;
- a guard;
- an operand of an arithmetic, comparison, or prefix operator;
- the left operand of `and` or `or`;
- a threaded value;
- a callee;
- an argument;
- an element;
- a key or value in a Map literal;
- an interpolation.

A tail call may pass a different number of arguments than its caller took.
It may call any function, a global as well as a lambda.

An error's trace, which [`global@try_call`] gives, omits the frames that tail calls replaced.

## Captures and closures

A lambda captures the bindings it uses from the scopes around it.
A function together with what it captured is a closure.

```frost
defn make_adder(n) -> fn x -> x + n
def add_five = make_adder(5)
add_five(3)
#= {result: 8}
```

Capture is lexical: a lambda uses the bindings visible where it is written, never those of whatever calls it.

```frost
def greeting = 'hello'
def greet = fn -> greeting
do {
    def greeting = 'goodbye'
    [greeting, greet()]
}
#= {result: ['goodbye', 'hello']}
```

```rejected-frost
defn get() -> secret
defn caller() -> {
    def secret = 1
    get()
}
```

This is rejected with "`secret` is not defined": `get` cannot see the bindings of its caller.

A lambda captures the value a binding has when the lambda is evaluated.
Values never change and bindings are never reassigned (see [`lang.overview`]), so a closure's captures never change ([`lang.types`]).
Each evaluation of a lambda captures its own values.
Closures kept in an Array or Map keep their own captures:

```frost
def adders = map([1, 2, 3], fn n -> fn x -> x + n)
map(adders, fn add -> add(10))
#= {result: [11, 12, 13]}
```

Captures pass through nested lambdas, to any depth:

```frost
def add3 = fn a -> fn b -> fn c -> a + b + c
add3(1)(2)(3)
#= {result: 6}
```

A lambda can capture only names bound before it (see [`lang.bindings`]).
For a lambda capturing a binding of a block that has ended, see [`lang.bindings`].

A function never changes its arguments (see [`lang.types`]).

## Function values

A function is a value like any other: it may be bound, passed as an argument, made by a call, and kept in an Array or Map (calling one: [`lang.expressions`]).
A function is [truthy](frost:lang.expressions).
Two functions are equal only if they are the same function (see [`lang.operators`]).
A function cannot be ordered or used in arithmetic ([`lang.operators`]), used as a Map key or indexed ([`lang.types.collections`]), or have a field read ([`lang.expressions`]); each raises an error.
[`global@to_string`] renders a function as a String.

### Globals for functions

These globals work with functions and their arguments:

| Global | Does |
|---|---|
| [`global@call`] | calls a function with an Array of arguments |
| [`global@curry`] | fixes a function's first arguments |
| [`global@bcurry`] | fixes a function's last arguments |
| [`global@compose`] | chains functions, each called with the one before's value |
| [`global@const`] | makes a function that gives one value, whatever its arguments |
| [`global@tap`] | calls a function on a value for its effect, giving the value back |
| [`global@inv`] | makes a function giving `not` of another's value |
| [`global@spread`] | makes a function of an Array from a function of several arguments |
| [`global@collect`] | gathers its arguments into an Array |
| [`global@rev_args`] | makes a function taking another's arguments in reverse order |
| [`global@and_then`] | calls a function on a value unless it is `null` |
| [`global@or_else`] | calls a function in place of a `null` value |
| [`global@mutual`] | builds functions that call each other |

## Abbreviated lambdas

An abbreviated lambda, `$(expr)`, is a short lambda whose parameters are placeholders in its body:

```frost
map([1, 2, 3], $($ * 2))
#= {result: [2, 4, 6]}
```

| Placeholder | Means |
|---|---|
| `$` | the first argument |
| `$1` to `$9` | the argument at that position; `$1` is `$` |
| `$$` | the arguments past the highest other placeholder, as an Array (a rest parameter) |

```frost
[$($ + $1)(5), $($2 - $1)(1, 10), $([$1, $$])(1, 2, 3), $($$)()]
#= {result: [10, 9, [1, [2, 3]], []]}
```

An abbreviated lambda captures like any lambda.
It has no function name, so it cannot call itself through the name its `def` binds.
It can call a named function around it:

```frost
defn fact(n) -> if n <= 1: 1 else: n * $(fact($ - 1))(n)
fact(5)
#= {result: 120}
```

### Abbreviated lambda syntax

The body is one expression.
Two, `$($ + 1; $ + 2)`, are rejected with "expected `)`, but found `;`".
For statements, use a `do` block (see [`lang.expressions`]).
The body may span lines:

```frost
def f = $(
    $1 * 10 +
    $2
)
f(4, 2)
#= {result: 42}
```

The `$` must touch its `(`: `$ (x)` is not an abbreviated lambda.
`$()` is rejected with "expected an expression, but found `)`".
`$0` and `$10` are not placeholders, and are rejected with the help "the placeholders are `$`, `$1` to `$9`, and `$$`".
A placeholder is not a prefix on a name: `$($x)` is the placeholder `$` followed by the name `x`, and is rejected with "expected `)`, but found `x`".

Braces that begin the body are a Map literal, never a block: `$({ def y = $; y })` is rejected with "expected a name or `[`, but found `def`".

```frost
def x = 5
[$({})(), $({x})(), $({[$]: 1})('k')]
#= {result: [{}, {x: 5}, {k: 1}]}
```

A placeholder in a format String's interpolation counts; a `$` in its literal text does not (see [`lang.types.text`]):

```frost
[$($'${$} items')(3), $($'costs $5')()]
#= {result: ['3 items', 'costs $5']}
```

### Arity of abbreviated lambdas

An abbreviated lambda takes as many arguments as its highest placeholder, gaps included: `$($3)` takes three, as `fn _, _, c -> c` would.
With `$$`, it also accepts any number more.

```frost
$($3)(1, 2)
#= {raises: 'expects 3 arguments, but was called with 2'}
```

Every placeholder written in the body counts, even one in a branch that is never taken, a short-circuited operand, or a value pattern:

```frost
$(if true: $1 else: $2)(1)
#= {raises: 'expects 2 arguments'}
```

An abbreviated lambda without placeholders takes no arguments.
It defers its body until called:

```frost
def later = $(error('not yet'))
def answer = $(42)
[is_function(later), answer()]
#= {result: [true, 42]}
```

### Nesting

An abbreviated lambda cannot hold another, even inside a lambda in its body: `$($($1))` is rejected with "an abbreviated lambda cannot be nested in another".
Inside one, `$(10)` would be a nested abbreviated lambda, not a call of the argument.
To call the argument, write a numbered placeholder:

```frost
$($1(10))(fn x -> x + 1)
#= {result: 11}
```

Abbreviated lambdas side by side are independent:

```frost
[$($ + 1), $($ * 2)] @ map(fn f -> f(5))
#= {result: [6, 10]}
```

A `fn` lambda inside an abbreviated lambda may read the abbreviated lambda's placeholders, though the compiler advises writing the outer function as a `fn` lambda too (see [`lang.errors`]).
To nest functions, write the outer one as a `fn` lambda:

```frost
def scale_all = fn factor -> $($ * factor)
map([1, 2], scale_all(3))
#= {result: [3, 6]}
```

### Where placeholders may appear

Placeholders exist only inside an abbreviated lambda.
Anywhere else, one is rejected, with the help "`$` placeholders work only inside `$( ... )`, like `$($ * 2)`":

```rejected-frost
fn x -> $ * 2
```

A placeholder is never bound by a definition: it cannot be a `def` or `defn` name, a parameter, a rest parameter, a match binding or rest binding, an `as` name, or a shorthand Map key in a pattern.
It is never a field name (`$.$1`) or a name key in a Map literal (`{$: 1}`).
In a pattern, it may be a value pattern or a computed key (see [`lang.patterns`]):

```frost
def same_as_first = $(match $2 { ($1) => 'same', _ => 'different' })
def lookup = $(do {
    def {[$1]: found} = $2
    found
})
[same_as_first(1, 1), same_as_first(1, 2), lookup('a', {a: 7})]
#= {result: ['same', 'different', 7]}
```
