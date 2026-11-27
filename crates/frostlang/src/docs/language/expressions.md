# Expressions

How Frost's expressions evaluate: truthiness, the `if`, `do`, and `match` expressions, calls, field access, and threading with `@`.

[`lang.overview`] describes how definitions and expressions make up a script's statements.
Operators and their precedence are on [`lang.operators`], and patterns on [`lang.patterns`].

## Parentheses

Parentheses group an expression and override precedence:

```frost
[1 + 2 * 3, (1 + 2) * 3]
#= {result: [7, 9]}
```

Inside parentheses, a line break does not end the expression, with a few exceptions that [`lang.lexical`] lists.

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
When a construct needs a yes or no answer, it tests the truthiness of a value.
Only `null` and `false` are falsy.
Every other value is truthy, including `0`, `0.0`, `-0.0`, the empty String, empty Bytes, the empty Array, the empty Map, every Function, and every [Opaque](frost:lang.types) value.

Here an Array holds values of every kind.
Keeping only its falsy values leaves just `null` and `false`.
`$(not $)` is an abbreviated lambda, a short form of `fn v -> not v` ([`lang.functions`]):

```frost
# an Opaque value from the standard library
def opaque = import('std.math').special_float('NaN')
def values = [null, false, true, 0, 0.0, -0.0, '', x'', [], {}, fn -> null, opaque]

values @ filter($(not $))
#= {result: [null, false]}
```

A condition does not have to be a Bool, and it is not compared with `true`.
For example, `1` is truthy, but `1 == true` is `false`:

```frost
[if 1: 'taken' else: 'not taken', 1 == true]
#= {result: ['taken', false]}
```

Truthiness decides:

- the conditions of `if` and `elif`;
- whether a `match` arm's guard lets the arm be taken (see [`lang.patterns`]);
- the results of the operators `and`, `or`, and `not` (see [`lang.operators`]);
- which elements [`global@filter`] keeps: those for which its function gives a truthy value.

## If expressions

An `if` expression chooses a value based on its conditions.
It is written `if condition: branch`, followed by any number of `elif condition: branch`, and optionally one final `else: branch`.
Frost has no `else if`: write `elif`.
Each branch is one expression.

```frost
defn size(n) -> if n < 10: 'small'
    elif n < 100: 'medium'
    else: 'large'

[size(5), size(50), size(500)]
#= {result: ['small', 'medium', 'large']}
```

The line breaks in that example are optional.
The same `if` can be written on one line:

```frost
def n = 50
if n < 10: 'small' elif n < 100: 'medium' else: 'large'
#= {result: 'medium'}
```

The conditions are tested in order until one is truthy.
The branch of that condition gives the value of the `if`.
Only that branch is evaluated.
The conditions after the truthy one are not evaluated either:

```frost
defn noisy(label, v) -> {
    print(label)
    v
}

if noisy('first', false): 1
elif noisy('second', true): 2
elif noisy('third', true): 3
else: error('never evaluated')
#= {result: 2, printed: ['first', 'second']}
```

If no condition is truthy and there is no `else`, the value is `null`.
This is true with `elif` too:

```frost
[if false: 1, if false: 1 elif false: 2]
#= {result: [null, null]}
```

### Where an `if` may appear

An `if` is an expression, so it can be used anywhere an expression can (think C's ternary `?:` operator).
It can be an argument, an operand, an element, a computed key, an interpolation, or a condition.
In parentheses, it can also be a callee.
This example uses an `if` as a computed key, in an interpolation, and as a callee that chooses between the functions [`global@minus`] and [`global@plus`]:

```frost
def n = 4
def parity = {[if n % 2 == 0: 'even' else: 'odd']: n}

[
    parity,
    $'${if n > 3: 'big' else: 'little'}',
    (if n > 3: minus else: plus)(n, 1),
]
#= {result: [{even: 4}, 'big', 3]}
```

### How far a branch extends

To apply an operator, a call, or `@` to the value of a whole `if`, wrap the `if` in parentheses:

```frost
def c = true
(if c: 1 else: 2) + 3
#= {result: 4}
```

Without parentheses, the last branch takes what follows it.
A branch extends as far to the right as it can.
In `if c: 1 else: 2 + 3`, the `+ 3` belongs to the `else` branch, not to the whole `if`:

```frost
def c = true
[if c: 1 else: 2 + 3, if not c: 1 else: 2 + 3]
#= {result: [1, 5]}
```

The same is true for comparisons, calls, and threading after a branch.
In `if c: f else: g(1)`, the `(1)` applies to `g` alone; when `c` is truthy, the value is `f` itself, not called.

When an `if` is inside a branch, the `elif` and `else` that follow belong to the inner `if` (the usual "dangling else" rule):

```frost
defn f(a, b) -> if a: if b: 'both' else: 'a only'

[f(true, true), f(true, false), f(false, true)]
#= {result: ['both', 'a only', null]}
```

When a branch is a lambda, the lambda's body ends at an `else`, so the `else` belongs to the `if`.
If the lambda's body is itself an `if`, that inner `if` takes the first `else`, as above:

```frost
defn f(c) -> if c: fn x -> x * 2 else: 3
defn g(c) -> if c: fn x -> if x: 1 else: 2 else: 3

[f(true)(4), f(false), g(true)(false), g(false)]
#= {result: [8, 3, 2, 3]}
```

A closing brace, bracket, or parenthesis ends any `if` inside it.
So an `else` after a `do` block, a lambda's block body, or a `match` belongs to the `if` outside it.
Here the `else` follows a `do` block:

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
To split a condition across lines, wrap the condition in parentheses.
Inside brackets, such as `(...)`, `[...]`, or a Map literal's braces, a condition may span lines without parentheses of its own.
A block's braces are not brackets in this sense; [`lang.lexical`] gives the full rule.
A `;` ends the `if`, so no `elif` or `else` may follow it.

A branch on its own line ends at its line break, like any expression.
Indentation has no meaning.
A second indented line after a branch is a separate statement, and it runs whatever the condition is:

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

The `do` is required.
A `{` alone starts a Map, not a block, so this is rejected:

```rejected-frost
def c = true
if c: { def x = 1; x } else: 2
```

Add `do` before the brace:

```frost
def c = true
if c: do { def x = 1; x } else: 2
#= {result: 1}
```

A `def`, `defn`, or `export` cannot be a branch on its own, since it is not an expression.

## Do expressions

A `do` expression is a block.
It is a single expression that begins a new scope ([`lang.bindings`]), may contain definitions, and evaluates to its final expression.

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
Blank lines and comments may appear between them.
With `;`, a short block fits on one line:

```frost
do { def a = 1; def b = 2; a + b }
#= {result: 3}
```

A block is evaluated each time it is reached: its statements run in order, then its final expression gives its value.

A block is an expression, so it can be used anywhere an expression can: as an operand, an argument, an element, a condition, or the value a `match` matches.
Calls, indexes, and field accesses written after its closing brace apply to its value:

```frost
[
    do { 1 } + do { 2 },
    do { $($ * 2) }(5),
    do { [10, 20] }[1],
]
#= {result: [3, 10, 20]}
```

A block's final expression may be a Map literal.
Inside a block, as anywhere, a statement that starts with `{` is a Map (see [`lang.types.collections`]):

```frost
do {
    def b = 2
    {a: 1, b}
}
#= {result: {a: 1, b: 2}}
```

Outside a lambda's body, braces alone never make a block.
`def x = { y + 1 }` is rejected; write `def x = do { y + 1 }`.
A lambda's block body is written without `do`: `fn x -> { ... }` (see [`lang.functions`]).

A block must end with an expression, so an empty block, or one that ends with a definition, is rejected.
`export` is not allowed in a block; it is allowed only at the top level ([`lang.modules`]).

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
A line break alone does not separate two arms.
A trailing comma is allowed ([`lang.lexical`]).
Patterns and guards are described on [`lang.patterns`].

### How a match evaluates

The value is evaluated once, before any arm is tried.

The arms are tried in the order they are written.
The first arm whose pattern matches, and whose guard (if it has one) is truthy, is taken.
Only the result of the taken arm is evaluated.
That result is the value of the `match`.

```frost
defn noisy(label, v) -> {
    print(label)
    v
}

match noisy('value', 2) {
    1 => error('never evaluated'),
    2 => 'two',
    _ => error('never evaluated'),
}
#= {result: 'two', printed: ['value']}
```

If no arm matches, the `match` raises a runtime error.
A `match` never evaluates to `null` just because no arm matched.

```frost
match 3 {
    1 => 'one',
    2 => 'two',
}
#= {raises: 'no match arm'}
```

This error can be caught like any other (see [`lang.errors`]).
A `match` with no arms, `match x {}`, is valid, and raises this error when it is evaluated.

A result is one expression.
For a result of several statements, use a `do` block:

```frost
match 4 {
    n if: n > 3 => do {
        def doubled = n * 2
        doubled + 1
    },
    _ => 0,
}
#= {result: 9}
```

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

A guarded `_` or bare-name arm is not a catch-all, so the arms after it can still be reached:

```frost
match 3 {
    n if: n > 5 => 'big',
    3 => 'three',
    _ => 'other',
}
#= {result: 'three'}
```

### Where a `match` may appear

A `match` is an expression, so it can be used anywhere an expression can: as an operand, an argument, a threaded value, a condition, a computed key, or the value another `match` matches.
Here one `match` is a threaded value and another is an operand:

```frost
def n = 2

[
    match n { 1 => 'one', _ => 'more' } @ to_upper(),
    match n { 1 => 10, _ => 20 } + 1,
]
#= {result: ['MORE', 21]}
```

Calls, indexes, and field accesses written after its closing brace apply to its value:

```frost
[
    match 1 { _ => [5, 6] }[1],
    match 1 { _ => $($ * 3) }(3),
    match 1 { _ => {a: 7} }.a,
]
#= {result: [6, 9, 7]}
```

The value after `match` may be an `if` or a lambda, even without parentheses.
Parentheses make it easier to read:

```frost
def c = true
match (if c: 1 else: 2) {
    1 => 'one',
    _ => 'other',
}
#= {result: 'one'}
```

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

The `{` must be on the same line as the end of the value before it, except inside brackets such as `(...)` ([`lang.lexical`]).

## Calls

A call is written `f(a, b)`: the callee, then its arguments in parentheses, separated by commas.
The callee is evaluated first, then the arguments from left to right, and then the call is made.

```frost
defn noisy(label, v) -> {
    print(label)
    v
}

noisy('callee', plus)(noisy('first', 1), noisy('second', 2))
#= {result: 3, printed: ['callee', 'first', 'second']}
```

The callee may be any expression: a name, a field access, an indexed element, the result of another call, a block, a `match`, an abbreviated lambda, and so on.
A lambda written with `fn`, an `if`, or an expression with an operator must be wrapped in parentheses to be a callee, as in `(fn x -> x * 2)(21)`.
This example calls the result of another call, a field access, an indexed element, and a lambda in parentheses:

```frost
defn adder(a) -> fn b -> a + b

def m = {inc: fn x -> x + 1}

[
    adder(1)(2),
    m.inc(1),
    [m.inc][0](2),
    (fn x -> x * 2)(21),
]
#= {result: [3, 2, 3, 42]}
```

Calling a value that is not a function raises an error:

```frost
5(1)
#= {raises: 'non-function'}
```

The arguments are evaluated before the call checks that the callee is a function, and before it checks the number of arguments.
So an error in an argument is raised before either check:

```frost
defn f(a) -> a

f(1, error('from the argument'))
#= {raises: 'from the argument'}
```

How parameters receive arguments, and what happens with the wrong number of arguments, is described on [`lang.functions`].

The arguments may be split across lines, and may end with a trailing comma.
The `(` of a call must be on the same line as the end of the callee ([`lang.lexical`]).

Arguments are always passed by position: Frost has no named arguments.
It also has no spread syntax; to call a function with an Array's elements as its arguments, use [`global@call`].

Values have no methods: write `len(xs)`, or `xs @ len()` with threading (see "Threading" below).
`xs.len()` is a field access followed by a call, not a method call: it reads the key `len` from `xs`, so it raises an error unless `xs` is a Map with a function at the key `len` (see "Field access" below).

## Field access

A field access, `m.name`, reads the value at the String key `name` of the Map `m`.
Field accesses can be chained, and can follow calls and indexes:

```frost
def user = {name: 'Ada', langs: [{name: 'Frost'}]}
defn get() -> user

[user.name, user.langs[0].name, get().name]
#= {result: ['Ada', 'Frost', 'Ada']}
```

A function read by field access is called like any other callee: `m.f(x)`.

If the key is missing, a field access raises an error (a key that is present with the value `null` gives `null`):

```frost
{name: 'Ada'}.age
#= {raises: 'no value at key'}
```

A field access on any value other than a Map raises an error, whatever the name:

```frost
[1, 2].first
#= {raises: 'cannot index'}
```

A field name is written the same way as a name (see [`lang.lexical`]).
`_`, the names of globals, and type names are all ordinary field names.
A field name is not a binding: `m.name` reads the key `"name"`, whatever the name `name` is bound to.

```frost
def name = 'unrelated'
def m = {a_1: 1, _: 2, map: 3, Int: 4, name: 5}

[m.a_1, m._, m.map, m.Int, m.name, name]
#= {result: [1, 2, 3, 4, 5, 'unrelated']}
```

A field name cannot be a keyword, a number, a String literal, or an expression in brackets.
To read any other key, or a key computed at run time, index the Map: `m['my-key']` (see [`lang.types.collections`]).
Indexing an Array works the same way: `xs[0]`, not `xs.0`.

Indexing and field access differ for a missing key: `m['k']` gives `null`, but `m.k` raises an error.

```frost
def m = {a: 1}
[m['b'], m['b'] or 'default']
#= {result: [null, 'default']}
```

Frost has no optional chaining such as `p?.a`.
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
Leaving out the parentheses is rejected:

```rejected-frost
[1, 2] @ len
```

Add the parentheses:

```frost
[1, 2] @ len()
#= {result: 2}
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

This means an error in the callee is raised before an error in the threaded value:

```frost
error('in the threaded value') @ (error('in the callee'))()
#= {raises: 'in the callee'}
```

### Chains

A chain of `@` is applied from left to right.
Each step threads the value of the step before it.
`a @ f(b) @ g(c)` is `g(f(a, b), c)`:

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

### Callees

The callee of a threaded call may be a name, a field access, an indexed element, a block, a `match`, an abbreviated lambda, or any expression in parentheses.
As in any call (see "Calls" above), a lambda written with `fn`, an `if`, or an expression with an operator must be in parentheses.
This example threads into a field access, an indexed element, a lambda in parentheses, an abbreviated lambda, and a block:

```frost
def m = {inc: $($ + 1)}
def fs = [$($ * 2)]

[
    1 @ m.inc(),
    1 @ fs[0](),
    1 @ (fn x -> x - 1)(),
    1 @ $($ + 10)(),
    1 @ do { plus }(2),
]
#= {result: [2, 2, 0, 11, 3]}
```

The threaded value goes into the first call only: `a @ f(x)(y)` is `f(a, x)(y)`.
To thread into the function that a call returns, wrap that call in parentheses: `a @ (f(x))()` is `f(x)(a)`.

```frost
defn adder(k) -> fn x -> x + k
defn subtract(k) -> fn x -> x - k

[5 @ adder()(10), 10 @ (subtract(3))()]
#= {result: [15, 7]}
```

The threaded value counts as one of the call's arguments.
So `5 @ f(1)` passes two arguments, and a function `f` of one parameter raises an error:

```frost
defn f(a) -> a

5 @ f(1)
#= {raises: 'called with 2'}
```

For a function `g` of two parameters, write exactly one argument in the parentheses; `5 @ g()` passes only one:

```frost
defn g(a, b) -> a

5 @ g()
#= {raises: 'called with 1'}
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

A lambda's body and an `else` branch extend as far to the right as they can, so an `@` that follows them belongs to them (see [`lang.functions`], and "How far a branch extends" above).
