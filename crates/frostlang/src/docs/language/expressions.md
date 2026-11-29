# Expressions

How Frost's expressions evaluate: truthiness, the `if`, `do`, and `match` expressions, calls, field access, and threading with `@`.

[`lang.overview`] describes how definitions and expressions make up a script's statements.
Operators and their precedence are on [`lang.operators`], and patterns on [`lang.patterns`].

## Parentheses

Parentheses group an expression and override precedence.
Inside them, a line break does not end the expression, with a few exceptions that [`lang.lexical`] lists.

## Evaluation order

Evaluation is left to right.
Operands, arguments, elements, and entries are evaluated in the order they are written.
The one exception is a threaded call, which evaluates its callee before the threaded value (see "Threading" below).

Precedence decides how operations group, not the order in which their operands are evaluated.
In `a + b * c`, the multiplication happens before the addition, but `a` is still evaluated before `b` and `c`:

```frost
defn noisy(label, v) -> {
    print(label)
    v
}

noisy('a', 1) + noisy('b', 2) * noisy('c', 3)
#= {result: 7, printed: ['a', 'b', 'c']}
```

Each construct's own order is described with the construct:

- calls, threading, `if`, and `match`: below;
- `and` and `or`, which may skip their right operand: [`lang.operators`];
- Array and Map literals: [`lang.types.collections`].

## Truthiness

Every value is either truthy or falsy.
Only `null` and `false` are falsy.
Every other value is truthy, including `0`, `0.0`, `-0.0`, the empty String, empty Bytes, the empty Array, the empty Map, every Function, and every [Opaque](frost:lang.types) value.

A condition is tested for truthiness, not compared with `true`.
So `1` is truthy, but `1 == true` is `false`:

```frost
[if 1: 'taken' else: 'not taken', 1 == true]
#= {result: ['taken', false]}
```

Truthiness decides:

- the conditions of `if` and `elif`;
- whether a `match` arm's guard lets the arm be taken (see [`lang.patterns`]);
- the results of the operators `and`, `or`, and `not` (see [`lang.operators`]);
- the results of test functions passed to globals, such as [`global@filter`], which keeps the elements for which its function gives a truthy value.

## If expressions

An `if` expression chooses a value based on its conditions.
It is written `if condition: branch`, followed by any number of `elif condition: branch`, and optionally one final `else: branch`.
Each branch is one expression.
An `if` can be used anywhere an expression can (think C's ternary `?:` operator).

```frost
defn size(n) -> if n < 10: 'small'
    elif n < 100: 'medium'
    else: 'large'

[size(5), size(50), size(500)]
#= {result: ['small', 'medium', 'large']}
```

The conditions are tested in order.
The branch of the first truthy condition gives the value of the `if`; no other branch, and no later condition, is evaluated.
If no condition is truthy and there is no `else`, the value is `null`:

```frost
[if false: 1, if false: 1 elif false: 2]
#= {result: [null, null]}
```

### How far a branch extends

A branch extends as far to the right as it can, so the last branch takes what follows it.
In `if c: 1 else: 2 + 3`, the `+ 3` belongs to the `else` branch, not to the whole `if`.
The same holds for a call or `@` after the last branch.
To apply an operator, a call, or `@` to the value of the whole `if`, wrap the `if` in parentheses:

```frost
def c = true
[if c: 1 else: 2 + 3, (if c: 1 else: 2) + 3]
#= {result: [1, 4]}
```

When an `if` is inside a branch, the `elif` and `else` that follow belong to the inner `if` (the usual "dangling else" rule):

```frost
defn f(a, b) -> if a: if b: 'both' else: 'a only'

[f(true, true), f(true, false), f(false, true)]
#= {result: ['both', 'a only', null]}
```

When a branch is a lambda, the lambda's body ends at an `else`, so the `else` belongs to the `if`:

```frost
defn f(c) -> if c: fn x -> x * 2 else: 3

[f(true)(4), f(false)]
#= {result: [8, 3]}
```

A closing brace, bracket, or parenthesis ends any `if` inside it.
So an `else` after a `do` block, a lambda's block body, or a `match` belongs to the `if` outside it:

```frost
defn f(a, b) -> if a: do { if b: 'both' } else: 'not a'

[f(true, true), f(true, false), f(false, true)]
#= {result: ['both', null, 'not a']}
```

### If layout

A branch may start on the line after its colon, even after blank lines and comments.
`elif` and `else` may each start a new line:

```frost
def n = 5
if n > 3:

    # a comment between the colon and its branch
    'big'
else:
    'little'
#= {result: 'big'}
```

The colon must be on the same line as the end of its condition.
To split a condition across lines, wrap it in parentheses ([`lang.lexical`] gives the full rule).

A branch on its own line ends at its line break, like any expression.
A second indented line after it is a separate statement, which runs whatever the condition is:

```frost
def c = false
if c:
    print('first')
    print('second')
#= {result: null, printed: ['second']}
```

### Branches of several statements

For a branch of several statements, use a `do` block (see "Do expressions" below):

```frost
def n = 4
if n > 3: do {
    def doubled = n * 2
    doubled + 1
}
else: 0
#= {result: 9}
```

Without `do`, the braces are a Map (see "Do expressions" below), so this is rejected:

```rejected-frost
def c = true
if c: { def x = 1; x } else: 2
```

## Do expressions

A `do` expression is a block: a single expression that begins a new scope ([`lang.bindings`]), may contain definitions, and evaluates to its final expression.

```frost
def area = do {
    def width = 3
    def height = 4
    width * height
}
area
#= {result: 12}
```

Statements in a block are separated by line breaks or `;`, as at the top level.

Braces without `do` make a block only as a lambda's body, `fn x -> { ... }`, and there only when they do not hold Map literal syntax ([`lang.functions`]).
Elsewhere, including inside a block, braces make a Map ([`lang.types.collections`]), so a block may end with a Map literal:

```frost
do {
    def b = 2
    {a: 1, b}
}
#= {result: {a: 1, b: 2}}
```

A block must end with an expression, so an empty block, or one that ends with a definition, is rejected.
`export` is rejected in a block; it goes only at the top level ([`lang.modules`]).

## Match expressions

A `match` expression compares a value against a series of arms.
Its value is the result of the first arm that matches.
It is written `match value { pattern => result, ... }`:

```frost
defn name(n) -> match n {
    1 => 'one',
    2 => 'two',
    _ => 'many',
}

[name(1), name(2), name(3)]
#= {result: ['one', 'two', 'many']}
```

Arms are separated by commas, even across lines.
A trailing comma is allowed ([`lang.lexical`]).
Patterns and guards are described on [`lang.patterns`].

### How a match evaluates

The value is evaluated once, before any arm is tried.
The arms are tried in the order they are written.
An arm with a guard is taken only if its guard is also truthy.
Only the result of the taken arm is evaluated.

If no arm matches, the `match` raises a runtime error, where an `if` would give `null`:

```frost
match 3 {
    1 => 'one',
    2 => 'two',
}
#= {raises: 'no match arm'}
```

A `match` with no arms, `match x {}`, is valid, and raises this error when it is evaluated.

A result is one expression; for several statements, use a `do` block, as in an `if` branch.
The names an arm's pattern binds are visible only in that arm's guard and result ([`lang.bindings`]).

### Unreachable arms

A catch-all arm matches every value.
It has no guard, and its pattern is one of these:

- a discard, `_`;
- a bare name, such as `n`;
- an alternative ([`lang.patterns`]) with one of those as an option, such as `0 | _`.

An arm after a catch-all arm can never be reached, so it is a compile error.
In this `match`, the `3` arm comes after a catch-all arm, so it is rejected:

```rejected-frost
def v = 3
match v {
    _ => 'anything',
    3 => 'three',
}
```

Put the catch-all arm last instead.

### Where a `match` may appear

A `match` can be used anywhere an expression can, such as a threaded value or an operand:

```frost
def n = 2

[
    match n { 1 => 'one', _ => 'more' } @ to_upper(),
    match n { 1 => 10, _ => 20 } + 1,
]
#= {result: ['MORE', 21]}
```

The value after `match` runs up to the `{` that opens the arms, so it may even be an `if` without parentheses, though parentheses read better: `match (if c: 1 else: 2) { ... }`.

### Match layout

An arm's result may start on the line after its `=>`:

```frost
match 'b' {
    'a' =>
        'first',
    _ =>
        'other',
}
#= {result: 'other'}
```

The `{` must be on the same line as the end of the value being matched ([`lang.lexical`] gives the full rule).

## Calls

A call is written `f(a, b)`: the callee, then its arguments in parentheses, separated by commas.
The callee is evaluated first, then the arguments from left to right, and then the call is made.

The callee may be any expression.
A lambda written with `fn`, an `if`, or an expression with an operator must be wrapped in parentheses to be a callee, as in `(fn x -> x * 2)(21)`.

The arguments are evaluated before the call checks that the callee is a function, and before it checks the number of arguments.
So an error in an argument is raised before either check:

```frost
defn f(a) -> a

f(1, error('from the argument'))
#= {raises: 'from the argument'}
```

The same holds when the callee is not a function:

```frost
def x = 5

x(error('from the argument'))
#= {raises: 'from the argument'}
```

How parameters receive arguments, and what happens with the wrong number of arguments, is described on [`lang.functions`].

Arguments are passed by position.
To call a function with an Array's elements as its arguments, use [`global@call`].

## Field access

A field access, `m.name`, reads the value at the String key `name` of the Map `m`.

If the key is missing, a field access raises an error (a key present with the value `null` gives `null`):

```frost
{name: 'Ada'}.age
#= {raises: 'no value at key'}
```

Indexing gives `null` for a missing key instead, which suits a fallback with `or`:

```frost
def m = {name: 'Ada'}
[m['age'], m['age'] or 'unknown']
#= {result: [null, 'unknown']}
```

A field access on any value other than a Map raises an error, whatever the name:

```frost
[1, 2].first
#= {raises: 'cannot index'}
```

A field name is written the same way as a name (see [`lang.lexical`]).
`_`, the names of globals, and type names are all ordinary field names:

```frost
def m = {a_1: 1, _: 2, map: 3, Int: 4}

[m.a_1, m._, m.map, m.Int]
#= {result: [1, 2, 3, 4]}
```

To read any other key, or a key computed at run time, index the Map: `m['my-key']` (see [`lang.types.collections`]).
An Array is indexed the same way: `xs[0]`.
To read a nested key that may be missing, use [`global@dig`].

A line that begins with `.` continues the line before it; [`lang.lexical`] gives the rule.

## Postfix chains

Calls, indexes, and field accesses are postfix: each one is written after the expression it applies to.
They chain from left to right, in any order:

```frost
def m = {fs: [fn -> [{v: 7}]]}
m.fs[0]()[0].v
#= {result: 7}
```

One written after the closing brace of a `do` block or a `match` applies to its value:

```frost
[
    do { [10, 20] }[1],
    match 1 { _ => len }([5, 6, 7]),
    match 1 { _ => {a: 7} }.a,
]
#= {result: [20, 3, 7]}
```

A lambda's block body also ends at its `}`, but a postfix after it applies to the lambda, not to the body's value ([`lang.functions`]).

They bind more tightly than any prefix or binary operator ([`lang.operators`]).
How they combine with the threading operator `@` is described under "Threading precedence" below.

## Threading

The threading operator `@` passes a value as the first argument of a call.
`a @ f(x)` means exactly `f(a, x)`, and `a @ f()` means `f(a)`.
(It is similar to `|>` in Elixir.)

```frost
[10 @ minus(3), minus(10, 3)]
#= {result: [7, 7]}
```

The right side of `@` must be a call, written with its parentheses, even when the call has no other arguments.
Field accesses and indexes before the first call are part of the callee: `x @ m.f(y)` is `m.f(x, y)`.

### Chains

A chain of `@` is applied from left to right.
Each step threads the value of the step before it.
`a @ f(b) @ g(c)` is `g(f(a, b), c)`.
Here `$($ > 1)` is an abbreviated lambda, short for `fn x -> x > 1` ([`lang.functions`]):

```frost
[1, 2, 3, 4] @ filter($($ > 1)) @ map($($ * 10))
#= {result: [20, 30, 40]}
```

A line that begins with `@` continues the line before it, so a chain can be split across lines before any `@`.
[`lang.lexical`] gives the continuation rules.
For example, with one step per line:

```frost
def xs = [1, 2, 3, 4]
xs
    @ filter($($ > 1))
    @ map($($ * 10))
#= {result: [20, 30, 40]}
```

### Threading into a returned function

The threaded value goes into the first call only: `a @ f(x)(y)` is `f(a, x)(y)`.
To thread into the function that a call returns, wrap that call in parentheses: `a @ (f(x))()` is `f(x)(a)`.

```frost
defn adder(k) -> fn x -> x + k
defn subtract(k) -> fn x -> x - k

[5 @ adder()(10), 10 @ (subtract(3))()]
#= {result: [15, 7]}
```

### Threading evaluation order

Since `a @ f(x)` is `f(a, x)`, it is evaluated the same way as that call: first the callee, then the threaded value, then the other arguments from left to right.
So the threaded value is written first, but evaluated second:

```frost
defn noisy(label, v) -> {
    print(label)
    v
}

noisy('threaded', 10) @ (noisy('callee', minus))(noisy('written', 3))
#= {result: 7, printed: ['callee', 'threaded', 'written']}
```

### Threading precedence

`@` binds more tightly than every prefix and binary operator ([`lang.operators`]).
`-3 @ inc()` is `-(inc(3))`, and `1 + 2 @ times(10)` is `1 + times(2, 10)`, where [`global@times`] is the function form of `*`:

```frost
defn inc(x) -> x + 1

[
    -3 @ inc(),
    (-3) @ inc(),
    1 + 2 @ times(10),
    (1 + 2) @ times(10),
]
#= {result: [-4, -2, 21, 30]}
```

To thread a negative number or the result of an operator, wrap it in parentheses: `(-3) @ inc()`.

A call, index, or field access written before `@` is part of the threaded value: `m.k @ f()` is `f(m.k)`.
One written after the threaded call applies to its result: `xs @ f()[0]` is `f(xs)[0]`.

```frost
defn inc(x) -> x + 1
defn tens(ys) -> ys @ map($($ * 10))

def m = {k: 5}

[m.k @ inc(), [1, 2] @ tens()[1]]
#= {result: [6, 20]}
```

An `@` after a lambda's expression body, or after an `if`'s last branch, belongs to that body or branch (see "How far a branch extends" above).
A block body ends at its `}`, so an `@` after it applies to the lambda ([`lang.functions`]).
