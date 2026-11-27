# Bindings

A binding gives a name to a value.
The `def` statement makes one; parameters, `defn`, and the patterns of `match` arms make others.
A binding is never reassigned.
A name is visible from its definition to the end of its scope.
A binding in an inner scope may shadow it.

## Definitions

A `def` statement binds a name to a value:

```frost
def x = 5
x
#= {result: 5}
```

The left side of `=` is a pattern, so a `def` may also destructure its value and bind several names at once:

```frost
def [first, ...others] = [1, 2, 3]
def {name} = {name: 'frost', version: 1}
[first, others, name]
#= {result: [1, [2, 3], 'frost']}
```

Every pattern form is described in [`lang.patterns`].
This page covers only the rules particular to `def`.

Each binding may read every binding made before it:

```frost
def a = 1
def b = a + 1
def c = a + b
[a, b, c]
#= {result: [1, 2, 3]}
```

A binding holds a value of any type, unchanged.
A name bound to `null` is still bound, and reading it yields `null`:

```frost
def nothing = null
[nothing, nothing or 'fallback', type(nothing)]
#= {result: [null, 'fallback', 'Null']}
```

A `def` is a statement, not an expression (see [`lang.overview`]).
It may appear at the top level of a script, in a `do` block (see [`lang.expressions`]), and in a lambda's block body (see [`lang.functions`]).
Anywhere else, it is rejected with "expected an expression, but found `def`".

`export def` exports what it binds; it is described in [`lang.modules`].

### Evaluation

A `def` evaluates its value once, where the `def` runs.
It then matches the pattern against that value.
Reading the name again does not evaluate the value again:

```frost
def x = do {
    print('computing')
    5
}
[x, x, x]
#= {result: [5, 5, 5], printed: ['computing']}
```

Definitions run in the order they are written, interleaved with the expressions around them:

```frost
def a = do {
    print('one')
    1
}
print('two')
def b = do {
    print('three')
    2
}
a + b
#= {result: 3, printed: ['one', 'two', 'three']}
```

An error raised while evaluating the value propagates out of the `def`.
Nothing after the `def` runs, neither with the name bound to `null` nor without it (raising and catching: [`lang.errors`]):

```frost
def x = error('boom')
print('after')
x
#= {raises: 'boom', printed: []}
```

A `def` runs only when control reaches it, so one in a branch not taken raises nothing ([`lang.errors`]).
It runs even if nothing reads its name, so its effects and errors happen:

```frost
def logged = print('ran')
def failed = 1 % 0
'unreached'
#= {raises: 'modulus by zero', printed: ['ran']}
```

If the value does not match the pattern, the `def` raises an error; see [`lang.patterns`].

### Guards

A `def` pattern may carry a type constraint, as any pattern may ([`lang.patterns`]), but it takes no guard.
`def x if: x > 0 = 1` is rejected with "expected `=`, but found `if`", and the help "a `def` pattern takes no guard; a guard belongs to a `match` arm".

### A definition must bind a name

A `def` pattern must bind at least one name.
A `def` whose pattern binds none is the compile error "this `def` binds no name".
These patterns bind nothing:

| Pattern | Example |
|---|---|
| A discard | `def _ = f()` |
| A literal | `def 1 = x`, `def null = x`, `def true = x` |
| A value pattern | `def (x) = 1` |
| An empty Array or Map pattern | `def [] = xs`, `def {} = m` |
| A pattern of only discards | `def [_, _] = pair` |

The rule holds even in code that never runs.
One bound name suffices; the other parts may be discards:

```frost
def [a, _] = [1, 2]
a
#= {result: 1}
```

### Malformed definitions

A `def` must give its pattern a value.
Line breaks in a `def` follow [`lang.lexical`].
Each of these is rejected:

| Written | Rejected with |
|---|---|
| `def x` | "expected `=`, but found a line break" |
| `def x 1` | "expected `=`, but found `1`" |
| `def x`, then `= 1` on the next line | "expected `=`, but found a line break" |
| `def x =`, then `1` on the next line | "expected an expression, but found a line break" |
| `def` alone | "expected a pattern, but found a line break" |
| `def + = 1` | "expected a pattern, but found `+`" |
| `def f(x) = x` | "`def` takes no parameters" |
| `def $ = 1` | "expected a pattern, but found `$`" |

A `def` followed by a name and `(` is taken for a function definition.
Its error, "`def` takes no parameters", carries a label suggesting `defn` with the name written: here, "to define a function, write `defn add(...) -> ...`".
For `export def` with parameters, see [`lang.modules`].

```rejected-frost
def add(x, y) -> x + y
```

The working form:

```frost
defn add(x, y) -> x + y
add(1, 2)
#= {result: 3}
```

The suggestion is not offered for `def _(x)` or `def f is Int(x)`, which `defn` cannot mean.
Each is rejected with "expected `=`, but found `(`".
`defn` is described in [`lang.functions`].

For the placeholders `$`, `$1` to `$9`, and `$$` in a `def` pattern, see [`lang.functions`].

## No reassignment

`=` appears only in a `def`.
There is no assignment: once bound, a name keeps its value to the end of its scope.
(Values never change either; see [`lang.overview`].)
An updated value is bound to a new name:

```rejected-frost
def count = 1
count = count + 1
```

This is rejected with the help "Frost values are immutable; bind an updated value to a new name with `def`".
The working form:

```frost
def count = 1
def next_count = count + 1
[count, next_count]
#= {result: [1, 2]}
```

An inner scope may also bind the same name again, shadowing the outer binding (see Shadowing, below).

Forms carried over from other languages are rejected, each with help naming the Frost form.
Where the help names the keyword, the operator, or the name, it repeats them as the script wrote them.
The help for a bound name's reassignment is the same whatever the name:

| Written | Help |
|---|---|
| `let x = 5` (also `let mut`, `let rec`) | Frost has no `let`; bind a name with `def`: `def x = ...` |
| `var count = 0` (also `const`, `local`, `val`, `mut`) | Frost has no `var`; bind a name with `def`: `def count = ...` |
| `x := 1` | Frost has no `:=`; bind a name with `def`: `def x = ...` |
| `x = 42`, with `x` not bound | Frost has no assignment; bind a new name with `def`: `def x = ...` |
| `x = x + 1`, with `x` bound | Frost values are immutable; bind an updated value to a new name with `def` |
| `x += 1` (also `-=`, `*=`, `/=`, `%=`) | Frost has no `+=`; bind the result to a new name with `def` |
| `x++`, `++x` | Frost has no `++`; bind the result to a new name with `def` |
| `x--` | Frost has no `--`; bind the result to a new name with `def` |
| `def a, b = 1, 2`, or `[a, b] = [1, 2]` | to bind several names, destructure with `def`: `def [a, b] = ...` |
| `add(a, b) = a + b` | define a function with `defn add(...) -> ...` |

Assignment to an element or an entry is rejected too (see [`lang.types`]).
Only `const` followed by a name draws its help.
`const(5)` is an ordinary call of the global [`global@const`]:

```frost
def five = const(5)
five()
#= {result: 5}
```

## Scope

Scope is lexical: a name refers to the binding visible where the name is written.
These are the scopes, each nested in the one around it:

| Scope | Its bindings |
|---|---|
| The script's top level | Its `def`, `defn`, and `export` definitions |
| A `do` block | Its `def` and `defn` definitions |
| A lambda | Its parameters, its rest parameter, a named lambda's function name, and the definitions of its block body |
| A `match` arm | Its pattern's bindings, visible in its guard and its result |

The globals are in a scope around every script's top level, and the names a host pre-binds are in a scope between the two (see [`lang.overview`]).
An `if` branch is an expression, not a scope of its own.
A `do` block in a branch is its own scope, as anywhere.

A binding is visible from its definition to the end of its scope, including in every scope nested inside:

```frost
def a = 1000
do {
    def b = 100
    do {
        def c = 10
        a + b + c
    }
}
#= {result: 1110}
```

It is not visible after its scope ends, nor in a sibling scope:

```rejected-frost
def y = do {
    def z = 1
    z
}
z
```

This is rejected with "`z` is not defined".
In the same way, a lambda's parameters and body bindings are not visible outside it.
An arm's bindings are not visible in another arm or after the `match`.

A binding made in a `do` block can outlive the block inside a lambda that captures it (captures: [`lang.functions`]):

```frost
def get = do {
    def secret = 'inner'
    fn -> secret
}
get()
#= {result: 'inner'}
```

### Names that are not defined

Reading a name that has no binding is a compile error, "`x` is not defined", so the script does not run at all (see [`lang.errors`]).
It is found wherever the name is written, including code that would never run: an untaken branch, a lambda never called, an operand of `and` or `or` that is skipped, a guard, a value pattern, a computed key, or an interpolation.

```rejected-frost
if false: missing
else: 2
```

This is rejected with "`missing` is not defined".

The discard `_` ([`lang.lexical`]) and a field name ([`lang.expressions`]) are not bindings.

### No forward references

A name is bound only from its definition on.
Reading it before its definition is the error "`x` is not defined".
This holds at the top level, in a block, and in a lambda body that runs only after the later definition:

```rejected-frost
def f = fn -> later
def later = 5
f()
```

This is rejected with "`later` is not defined".

A `def`'s value cannot read the name the `def` binds.
A destructuring `def`'s value cannot read any name its pattern binds:

```rejected-frost
def x = x
def [a, b] = [1, a]
```

Each line is rejected with "`x` is not defined" and "`a` is not defined" in turn.
How a function calls itself is described in [`lang.functions`].

A `def`'s value may still bind its own name in an inner scope:

```frost
def block = do {
    def block = 5
    block
}
def param = fn param -> param
[block, param(7)]
#= {result: [5, 7]}
```

## Redefinition

A name may be bound once per scope.
A second `def`, `defn`, or `export def` of a name in the same scope is the error "`x` is already bound".
This holds whatever the value, and even after the first binding has been read:

```rejected-frost
def x = 1
def y = x
def x = 2
```

The rule holds in every scope, and in code that never runs.
The rule also covers a pattern ([`lang.patterns`]) and a parameter list ([`lang.functions`]).

A lambda's parameters, its rest parameter, and a named lambda's function name share one scope with its block body, so the body cannot rebind them:

```rejected-frost
def f = fn x -> {
    def x = 2
    x
}
```

This is rejected with "`x` is already bound".

A `do` block is a new scope, so a `do` block in the body, or a `do` block as the whole body, may rebind a parameter, as may a nested lambda:

```frost
def f = fn x -> do {
    def x = x + 1
    x
}
f(1)
#= {result: 2}
```

In the same way, a `do` block in a match arm's result may rebind the arm's bindings:

```frost
defn bump(v) -> match v {
    x => do {
        def x = x + 1
        x
    },
}
bump(3)
#= {result: 4}
```

The discard `_` may repeat, since it binds nothing ([`lang.patterns`]).
Sibling scopes, such as two `do` blocks or two lambdas, may each bind the same name:

```frost
def a = do {
    def y = 1
    y
}
def b = do {
    def y = 2
    y
}
a + b
#= {result: 3}
```

## Shadowing

A binding in an inner scope with the name of an outer binding shadows it.
Inside the inner scope, the name refers to the inner binding.
After the scope ends, the outer binding is visible again, unchanged.
A shadow may have any type, including Null, at any depth:

```frost
def x = 1
def inner = do {
    def x = 'one'
    def deeper = do {
        def x = null
        x
    }
    [x, deeper]
}
[inner, x]
#= {result: [['one', null], 1]}
```

A shadow begins at its definition.
Before it, the inner scope reads the outer binding.
The shadow's own value may read the name it shadows:

```frost
def x = 1
do {
    def before = x
    def x = x + 1
    [before, x]
}
#= {result: [1, 2]}
```

A lambda created before a shadow keeps the outer binding, since it captures the binding visible where it is written (see [`lang.functions`]):

```frost
def x = 1
def outer = fn -> {
    def inner = fn -> x
    def x = 2
    [inner(), x]
}
outer()
#= {result: [1, 2]}
```

Parameters, rest parameters, named lambdas' function names, and match arm bindings shadow outer names as `def` does:

```frost
def x = 'outer'
def f = fn x -> x
def g = fn ...x -> x
def h = fn x(n) -> if n > 0: x(n - 1) else: 'named'
def r = match 'arm' {
    x => x,
}
[f('param'), g(1, 2), h(1), r, x]
#= {result: ['param', [1, 2], 'named', 'arm', 'outer']}
```

### Shadowing globals

A global is an ordinary name in the scope around the top level.
Any binding may shadow it: a `def`, `defn`, or `export def`, a parameter, a named lambda's function name, or a match arm binding.
The shadow ends with its scope, and the global is visible again after it:

```frost
def inner = do {
    def type = 5
    type + 1
}
[inner, type(1)]
#= {result: [6, 'Int']}
```

A global's name, like any name, may be bound once per scope: a second `def` of [`global@len`] at the top level is "`len` is already bound".
A shadow's value may read the global it shadows:

```frost
def len = fn xs -> len(xs) * 2
len([1, 2, 3])
#= {result: 6}
```

A shadow replaces the global for every read of the name in its scope, so a shadowed [`global@print`] does not print:

```frost
def print = fn s -> 'kept: ' + s
print('hello')
#= {result: 'kept: hello', printed: []}
```

Shadowing changes only the script's own reads of the name.
The modules the script imports still read the global.
The globals keep their behavior, including any global that uses another: [`global@curry`] works the same with [`global@call`] shadowed.

```frost
def call = fn ...rest -> 'mine'
def add1 = curry(fn a, b -> a + b, 1)
[add1(2), call(1)]
#= {result: [3, 'mine']}
```

A type name such as `String` is not a global but a contextual keyword.
Binding one is valid, and draws a warning (see [`lang.lexical`]).

## Unused bindings

A binding that nothing reads draws a warning; see [`lang.errors`].
