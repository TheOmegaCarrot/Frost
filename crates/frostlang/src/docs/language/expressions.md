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

Inside them, line breaks are insignificant, with a few exceptions that [`lang.lexical`] lists.

## Evaluation order

Evaluation is left to right.
Operands, arguments, elements, and entries are evaluated in the order they are written, except where a construct states its own order: a threaded call evaluates its callee before the threaded value (see "Threading" below).
Precedence decides how operations group, not the order their operands are evaluated in.
In `a + b * c`, the multiplication happens before the addition, yet `a` is evaluated before `b` and `c`:

```frost
defn noisy(label, v) -> {
    print(label)
    v
}
noisy('a', 1) + noisy('b', 2) * noisy('c', 3)
#= {result: 7, printed: ['a', 'b', 'c']}
```

Each construct's own order is stated where it is documented: calls, threading, `if`, and `match` below;
`and` and `or`, which may skip their right operand, on [`lang.operators`];
Array and Map literals on [`lang.types.collections`].

## Truthiness

Every value is either truthy or falsy.
A construct that needs a yes or no tests its value's truthiness.
Only `null` and `false` are falsy.
Every other value is truthy, including `0`, `0.0`, `-0.0`, the empty String, empty Bytes, the empty Array, the empty Map, every Function, and every Opaque:

```frost
def opaque = import('std.math').special_float('NaN')
def values = [null, false, true, 0, 0.0, -0.0, '', x'', [], {}, fn -> null, opaque]
values @ map(fn v -> if v: 'truthy' else: 'falsy')
#= {result: ['falsy', 'falsy', 'truthy', 'truthy', 'truthy', 'truthy', 'truthy', 'truthy', 'truthy', 'truthy', 'truthy', 'truthy']}
```

A condition need not be a Bool.
It is never compared to `true`.
`1` is truthy, though `1 == true` is `false`:

```frost
[if 1: 'taken' else: 'not taken', 1 == true]
#= {result: ['taken', false]}
```

Truthiness decides:

- the conditions of `if` and `elif`;
- a `match` arm's guard (see [`lang.patterns`]);
- the operators `and`, `or`, and `not` (see [`lang.operators`]);
- which elements [`global@filter`] keeps, by its predicate's result.

## If expressions

An `if` expression chooses a value by its conditions.
It is written `if condition: branch`, followed by any number of `elif condition: branch`, and at most one `else: branch`.
Each branch is one expression.

```frost
defn size(n) -> if n < 10: 'small'
    elif n < 100: 'medium'
    else: 'large'
[size(5), size(50), size(500)]
#= {result: ['small', 'medium', 'large']}
```

These line breaks are optional.
The same `if` may sit on one line:

```frost
def n = 50
if n < 10: 'small' elif n < 100: 'medium' else: 'large'
#= {result: 'medium'}
```

The conditions are tested in order until one is truthy.
That condition's branch is the value.
Only the taken branch is evaluated.
No condition after the truthy one is evaluated either:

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

Without an `else`, when no condition is truthy, the value is `null`.
This holds with `elif` too:

```frost
[if false: 1, if false: 1 elif false: 2]
#= {result: [null, null]}
```

The value of an `if` is its branch's value, unchanged, whatever its type:

```frost
[if 'x': 0 else: 1, if true: false else: true, if true: null else: 1]
#= {result: [0, false, null]}
```

### Where an `if` may appear

An `if` is an expression, usable anywhere one is: as an argument, an operand, an element, a computed key, an interpolation, a condition, or, in parentheses, a callee.
(Think C's ternary `?:` operator.)

```frost
def n = 4
def parity = {[if n % 2 == 0: 'even' else: 'odd']: n}
[parity, $'${if n > 3: 'big' else: 'little'}', (if n > 3: minus else: plus)(n, 1)]
#= {result: [{even: 4}, 'big', 3]}
```

A branch extends as far right as it can.
`if c: 1 else: 2 + 3` adds `3` only in the `else` branch, never to the whole `if`.
The same holds for comparisons, calls, and threading after a branch: `if c: f else: g(1)` calls only `g`.

```frost
def c = true
[if c: 1 else: 2 + 3, if not c: 1 else: 2 + 3]
#= {result: [1, 5]}
```

To end an `if` before an operator that follows it, wrap the `if` in parentheses:

```frost
def c = true
(if c: 1 else: 2) + 3
#= {result: 4}
```

An `if` inside a branch takes the `elif` and `else` that follow it, so a dangling `else` binds the inner `if`:

```frost
defn f(a, b) -> if a: if b: 'both' else: 'a only'
[f(true, true), f(true, false), f(false, true)]
#= {result: ['both', 'a only', null]}
```

A lambda as a branch ends at an `else` after its body, so the `else` belongs to the `if`.
If the lambda's body is itself an `if`, that inner `if` takes the first `else`, as above:

```frost
defn f(c) -> if c: fn x -> x * 2 else: 3
defn g(c) -> if c: fn x -> if x: 1 else: 2 else: 3
[f(true)(4), f(false), g(true)(false), g(false)]
#= {result: [8, 3, 2, 3]}
```

A closing brace, bracket, or parenthesis ends any `if` inside it.
So an `else` after a `do` block, a lambda's block body, or a `match` binds the `if` outside it:

```frost
defn f(a, b) -> if a: do { if b: 'both' } else: 'not a'
[f(true, true), f(true, false), f(false, true)]
#= {result: ['both', null, 'not a']}
```

### If layout

A branch may start on a line after its colon, even past blank lines and comments.
`elif` and `else` may start later lines:

```frost
def n = 5
if n > 3:

    # a comment between the colon and its branch
    'big'
else:
    'little'
#= {result: 'big'}
```

The colon stays on its condition's line.
A condition spanning lines needs parentheses, unless the `if` is already inside brackets ([`lang.lexical`]).

A branch on its own line ends at its line break, like any expression.
Indentation is insignificant: a second indented line after a branch is a statement of its own, which runs whatever the condition:

```frost
def c = false
if c:
    print('first')
    print('second')
#= {result: null, printed: ['second']}
```

A branch of several statements is written as a `do` block (see "Do expressions" below):

```frost
def n = 4
if n > 3: do {
    def doubled = n * 2
    doubled + 1
}
else: 0
#= {result: 9}
```

### If errors

These are compile errors:

| Written | Problem |
|---|---|
| `if : 1` | the condition is missing |
| `if c 1` | the colon after the condition is missing: `if` takes a colon after its condition |
| `if c:` or `if c: 1 else:` | a branch is missing |
| `else: 1` or `elif c: 1` with no `if` before | an `elif` or `else` continues nothing |
| `if a: 1 else: 2 elif b: 3` | an `elif` after the `else` |
| `if a: 1 else: 2 else: 3` | a second `else` |
| `if a: 1; else: 2` | the `;` ends the `if` ([`lang.lexical`]) |
| `if c: def x = 1` | a definition is a statement, not an expression; it cannot be a branch |

`export` cannot be a branch either: it is only allowed at the top level (see [`lang.modules`]).

Forms from other languages are rejected, each with a help line at the Frost form:

| Written | Frost form |
|---|---|
| `if c { ... }`, `if (c) { ... }` | `if c: ...`, or `if c: do { ... }` for statements |
| `if c: { def x = 1; x }` | `if c: do { def x = 1; x }`; after a colon, `{` starts a Map |
| `if c then 1` | `if c: 1` |
| `else if`, `elsif`, `elseif` | `elif` |
| `unless c: 1` | `if not c: 1` |
| `if c: 1 end` | `if c: 1`; Frost has no `end` |
| `c ? 1 : 2` | `if c: 1 else: 2` |
| `1 if c else 2` | `if c: 1 else: 2` |
| `if c: return 1` | `if c: 1`; Frost has no `return` (see [`lang.functions`]) |

```rejected-frost
def c = true
if c: { def x = 1; x } else: 2
```

The block above is a compile error, whose help reads "`{` starts a Map here; for a block of statements, use `do { ... }`".
The working form:

```frost
def c = true
if c: do { def x = 1; x } else: 2
#= {result: 1}
```

## Do expressions

A `do` expression is a block: a single expression that begins a new scope ([`lang.bindings`]), allows `def` and `defn` statements within, and evaluates to its final expression.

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
Blank lines and comments may sit among them.

```frost
do { def a = 1; def b = 2; a + b }
#= {result: 3}
```

A block runs where it is reached.
Its statements run once each, in order, and then its final expression is evaluated.
A block runs afresh each time it is reached, such as in a lambda's body on each call:

```frost
def f = fn n -> do {
    def m = n * 2
    m + 1
}
[f(1), f(2), f(1)]
#= {result: [3, 5, 3]}
```

A block is an expression, usable anywhere one is: as an operand, an argument, an element, a condition, or the value a `match` matches.
Calls, indexes, and field accesses written after its closing brace apply to its value:

```frost
[do { 1 } + do { 2 }, do { fn x -> x * 2 }(5), do { [10, 20] }[1]]
#= {result: [3, 10, 20]}
```

A block's final expression may be a Map literal: inside a block, as anywhere, `{` starting a statement begins a Map (see [`lang.types.collections`]).

```frost
do {
    def b = 2
    {a: 1, b}
}
#= {result: {a: 1, b: 2}}
```

A lambda's block body is written without `do`: `fn x -> { ... }` (see [`lang.functions`]).

### Do errors

These are compile errors:

| Written | Problem |
|---|---|
| `do {}`, a block of only comments, or a block of only `;` | "`do` block must contain at least one expression" |
| `do { def x = 5 }` | "`do` block must end with an expression, not a definition"; this holds for `defn` and a destructuring `def` too |
| `do { export def x = 1; x }` | `export` is only allowed at the top level |
| `do 42` | the `{` is missing |
| `do { 1 2 }` | two expressions need a line break or `;` between them |

Forms from other languages are rejected, each with a help line:

| Written | Frost form |
|---|---|
| `def x = { y + 1 }` | `def x = do { y + 1 }`; braces alone start a Map |
| `do { x = 1; x }` | `do { def x = 1; x }`; Frost has no assignment |
| `do { 1 } end` | `do { 1 }`; Frost has no `end` |

## Match expressions

A `match` expression compares a value against a series of arms and evaluates the result of the first arm that matches.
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

Arms are comma-separated, even across lines: a line break does not separate arms.
A trailing comma is permitted ([`lang.lexical`]).
Patterns, including guards, are on [`lang.patterns`].

### How a match evaluates

The value is evaluated once, before any arm is tried.
If evaluating it raises an error, no arm is tried.

The arms are tried in the order written.
The first arm whose pattern matches and whose guard, if any, is truthy is taken.
Only the taken arm's result is evaluated.
Its value is the value of the `match`.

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

If no arm matches, the `match` raises a runtime error naming the value.
It never evaluates to `null` for want of an arm.

```frost
match 3 {
    1 => 'one',
    2 => 'two',
}
#= {raises: 'no match arm matches the value: 3'}
```

This error is caught like any other (see [`lang.errors`]).
A `match` with no arms, `match x {}`, is valid, and raises this error when evaluated.

A result is one expression.
For several statements, the result is a `do` block:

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

An arm's pattern binds names for that arm's guard and result only ([`lang.bindings`]).

### Unreachable arms

A catch-all arm matches every value: its pattern is a discard `_`, a bare name, or an alternative with such a branch, and it has no guard.
An arm after a catch-all arm is never tried, and is a compile error: "this match arm is never reached".

```rejected-frost
def v = 3
match v {
    _ => 'anything',
    3 => 'three',
}
```

An arm after a guarded catch-all is reachable, since the guard may be falsy:

```frost
match 3 {
    n if: n > 5 => 'big',
    3 => 'three',
    _ => 'other',
}
#= {result: 'three'}
```

### Where a `match` may appear

A `match` is an expression, usable anywhere one is: as an operand, an argument, a threaded value, a condition, a computed key, or the value another `match` matches.

```frost
def n = 2
[match n { 1 => 'one', _ => 'more' } @ to_upper(), match n { 1 => 10, _ => 20 } + 1]
#= {result: ['MORE', 21]}
```

Calls, indexes, and field accesses written after its closing brace apply to its value:

```frost
[match 1 { _ => [5, 6] }[1], match 1 { _ => fn x -> x * 3 }(3), match 1 { _ => {a: 7} }.a]
#= {result: [6, 9, 7]}
```

The value after `match` may be an `if` or a lambda, without parentheses:

```frost
match if true: 1 else: 2 {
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

Outside brackets, the `{` stays on the line of the value it follows ([`lang.lexical`]).

### Match errors

These are compile errors:

| Written | Problem |
|---|---|
| `match { 1 => 2 }` | the value is missing: `match` takes the value to match before its `{` |
| `match v 1 => 2 }` or `match v { 1 => 2` | a brace is missing |
| `match v ( _ => 1 )` | `match` arms go in braces |
| `match v { => 2 }` | the pattern is missing |
| `match v { 1 2 }` | the `=>` is missing |
| `match v { 1 => }` | the result is missing |
| `match v { 1 => 2,, _ => 3 }` | a doubled comma |
| `match v { 1 => 'a'` followed by `2 => 'b' }` on the next line | arms separated by a line break: separate `match` arms with `,`, even across lines |
| `match v { 1 => 2; 3 }` | statements in a result: a `match` arm's result is one expression |
| `match v { 1 => def x = 1 }` | a definition is not an expression |

Forms from other languages are rejected, each with a help line:

| Written | Frost form |
|---|---|
| `switch (v) { ... }` | `match v { ... }` |
| `match v { case 1: 2 }` | `match v { 1 => 2 }`; Frost's `match` has no `case` |
| `match v { 1 -> 2 }` or `match v { 1: 2 }` | `match v { 1 => 2 }`; a `match` arm is written `pattern => result` |
| `match v { else => 3 }` | `match v { _ => 3 }`; a catch-all arm is `_ => ...` |
| `match v { n = 1 => 2 }` | `match v { n if: n == 1 => 2 }`; Frost's equality is `==` |

## Calls

A call is written `f(a, b)`: the callee, then its arguments in parentheses, separated by commas.
The callee is evaluated first, then the arguments, left to right, then the call is made.

```frost
defn noisy(label, v) -> {
    print(label)
    v
}
noisy('callee', plus)(noisy('first', 1), noisy('second', 2))
#= {result: 3, printed: ['callee', 'first', 'second']}
```

The arguments are evaluated before the callee is checked to be a function, and before the number of arguments is checked.
So an error in an argument is raised before either check:

```frost
def n = 5
n(error('from the argument'))
#= {raises: 'from the argument'}
```

```frost
defn f(a) -> a
f(1, error('from the argument'))
#= {raises: 'from the argument'}
```

The callee is any expression: a name, a field access, an indexed element, the result of another call, or a parenthesized lambda, which is then called at once.

```frost
defn adder(a) -> fn b -> a + b
def m = {inc: fn x -> x + 1}
[adder(1)(2), m.inc(1), [m.inc][0](2), (fn x -> x * 2)(21)]
#= {result: [3, 2, 3, 42]}
```

Calling a value that is not a function raises an error:

```frost
5(1)
#= {raises: 'attempt to call non-function value of type Int'}
```

How parameters receive arguments, and what a wrong number of arguments does, is on [`lang.functions`].

Arguments may span lines and take a trailing comma, and the `(` of a call stays on the callee's line ([`lang.lexical`]).

Forms from other languages are rejected, each with a help line:

| Written | Frost form |
|---|---|
| `print x`, `print 'hi'` | `print(x)`: call a function with parentheses |
| `f(x: 1)`, `f(x = 1)` | `f(1)`: Frost has no named arguments; pass arguments in order |
| `f(...xs)`, `f(*xs)` | `call(f, xs)`: Frost has no spread; [`global@call`] calls a function with an Array's elements as its arguments |
| `print $ 1 + 2` | `print(1 + 2)`: Frost has no `$` operator |
| `obj:method(x)` | `method(obj, x)` or `obj @ method(x)`: Frost values have no methods |

## Field access

A field access, `m.name`, reads the value at the String key `name` of the Map `m`.
Field accesses chain, and apply after calls and indexes.
A function read by field access is called like any callee: `m.f(x)`.

```frost
def user = {name: 'Ada', langs: [{name: 'Frost'}]}
defn get() -> user
[user.name, user.langs[0].name, get().name]
#= {result: ['Ada', 'Frost', 'Ada']}
```

A key whose value is `null` reads `null`.
A missing key raises an error ([`lang.errors`] gives its message):

```frost
{name: 'Ada'}.age
#= {raises: 'no value at key "age"'}
```

A field access on anything but a Map raises an error, whatever the name:

```frost
[1, 2].first
#= {raises: 'cannot index value of type Array'}
```

`xs.len()` is a field access, not a method call ([`lang.overview`]).

A field name is written as a name is (see [`lang.lexical`]).
`_` and names like global or type names are ordinary field names.
A field name is never a keyword, a String literal, or a bracketed expression.
A field name is not a binding: `m.name` reads the key `"name"` whatever the name `name` is bound to.

```frost
def name = 'unrelated'
def m = {a_1: 1, _: 2, map: 3, Int: 4, name: 5}
[m.a_1, m._, m.map, m.Int, m.name, name]
#= {result: [1, 2, 3, 4, 5, 'unrelated']}
```

Any other key, or a key computed at run time, is read by indexing the Map: `m['my-key']` (see [`lang.types.collections`]).
Indexing differs from field access for a missing key: `m['k']` gives `null`, while `m.k` raises an error.

```frost
def m = {a: 1}
[m['b'], m['b'] or 'default']
#= {result: [null, 'default']}
```

A line beginning with `.` continues the line before; [`lang.lexical`] gives the rule.

Forms from other languages are rejected, each with a help line:

| Written | Frost form |
|---|---|
| `t.0` | `t[0]`: index an Array with brackets |
| `x.do` | `x['do']`: `do` is a keyword; index with brackets instead |
| `p?.a` | [`global@dig`], like `dig(p, 'a')`: Frost has no optional chaining |
| `math::sqrt(4)` | `math.sqrt(4)`: Frost has no `::` |

## Postfix chains

Calls, indexes, and field accesses are postfix: each is written after the expression it applies to.
They chain left to right, in any order:

```frost
def m = {fs: [fn -> {v: 7}]}
m.fs[0]().v
#= {result: 7}
```

They bind tighter than every other operator ([`lang.operators`]).

## Threading

The threading operator `@` passes a value as the first argument of a call.
`a @ f(x)` means exactly `f(a, x)`, and `a @ f()` means `f(a)`.
(It is similar to `|>` in Elixir.)

```frost
[10 @ minus(3), minus(10, 3)]
#= {result: [7, 7]}
```

The right side of `@` must be a call, with its parentheses, even when the call has no written arguments.

### Threading evaluation order

Since `a @ f(x)` is `f(a, x)`, it evaluates as that call does: the callee first, then the threaded value, then the written arguments, left to right.
The threaded value is written first, yet evaluated second:

```frost
defn noisy(label, v) -> {
    print(label)
    v
}
noisy('threaded', 10) @ (noisy('callee', minus))(noisy('written', 3))
#= {result: 7, printed: ['callee', 'threaded', 'written']}
```

So an error in the callee is raised before one in the threaded value:

```frost
error('in the threaded value') @ (error('in the callee'))()
#= {raises: 'in the callee'}
```

### Chains

A chain of `@` applies left to right, each step threading the previous step's value.
`a @ f(b) @ g(c)` is `g(f(a, b), c)`:

```frost
[1, 2, 3, 4] @ filter(fn x -> x > 1) @ map(fn x -> x * 10)
#= {result: [20, 30, 40]}
```

A line beginning with `@` continues the line before, so a chain may put one step per line.
[`lang.lexical`] gives the continuation rules.

```frost
def xs = [1, 2, 3, 4]
xs
    @ filter(fn x -> x > 1)
    @ map(fn x -> x * 10)
#= {result: [20, 30, 40]}
```

### Callees

The callee of a threaded call is a name, a field path, an indexed element, a parenthesized expression or lambda, an abbreviated lambda, or a block.

```frost
def m = {inc: fn x -> x + 1}
def fs = [fn x -> x * 2]
[1 @ m.inc(), 1 @ fs[0](), 1 @ (fn x -> x - 1)(), 1 @ $($ + 10)(), 1 @ do { plus }(2)]
#= {result: [2, 2, 0, 11, 3]}
```

The threaded value goes into the first call only: `a @ f(x)(y)` is `f(a, x)(y)`.
Parenthesizing a call that returns a function makes its result the callee: `a @ (f(x))()` is `f(x)(a)`.

```frost
defn adder(k) -> fn x -> x + k
defn subtract(k) -> fn x -> x - k
[5 @ adder()(10), 10 @ (subtract(3))()]
#= {result: [15, 7]}
```

The threaded value counts toward the call's arguments.
A function of one parameter takes no written argument after `@`:

```frost
defn f(a) -> a
5 @ f(1)
#= {raises: 'expects 1 argument, but was called with 2'}
```

A function of two parameters takes exactly one:

```frost
defn g(a, b) -> a
5 @ g()
#= {raises: 'expects 2 arguments, but was called with 1'}
```

### Threading precedence

`@` is postfix, like a call, so it binds tighter than every prefix and binary operator ([`lang.operators`]).
`-3 @ inc()` is `-(inc(3))`, and `1 + 2 @ times(10)` is `1 + times(2, 10)`:

```frost
defn inc(x) -> x + 1
[-3 @ inc(), (-3) @ inc(), 1 + 2 @ times(10), (1 + 2) @ times(10)]
#= {result: [-4, -2, 21, 30]}
```

A call, index, or field access written before `@` belongs to the threaded value: `m.k @ f()` is `f(m.k)`.
One written after the threaded call applies to its result: `xs @ f()[0]` is `f(xs)[0]`.

```frost
defn inc(x) -> x + 1
defn tens(ys) -> map(ys, fn y -> y * 10)
def m = {k: 5}
[m.k @ inc(), [1, 2] @ tens()[1]]
#= {result: [6, 20]}
```

A lambda's body and an `else` branch extend as far right as they can, so a following `@` belongs to them (see [`lang.functions`], and "If expressions" above).

### Threading errors

`@` before something that is not a call is a compile error: "the right side of `@` must be a call".
Where the right side is a name, a field path, or an indexed element, the error suggests the call, such as "try `len()`".

```rejected-frost
[1, 2] @ len
```

The working form:

```frost
[1, 2] @ len()
#= {result: 2}
```

Forms from other languages are rejected, each with a help line at `@`:

| Written | Frost form |
|---|---|
| `xs \|> f()` | `xs @ f()`: Frost threads a value into a call with `@` |
| `xs \| f()` | `xs @ f()` |
