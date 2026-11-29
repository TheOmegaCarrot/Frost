# Bindings

A binding gives a name to a value.
The `def` statement makes one.
Parameters, `defn`, and the patterns of `match` arms make others.
A binding is never reassigned.
A name is visible from its definition to the end of its scope.
An inner scope may bind the same name again, which hides (shadows) the outer binding.

## Definitions

A `def` statement binds a name to a value:

```frost
def x = 5
x
#= {result: 5}
```

The left side of `=` is a pattern (see [`lang.patterns`]).
So a `def` can also take its value apart and bind several names at once:

```frost
def [first, ...others] = [1, 2, 3]
def {name} = {name: 'frost', version: 1}
[first, others, name]
#= {result: [1, [2, 3], 'frost']}
```

A `def` pattern may have a type constraint, as in a `match` arm, but not a guard:

```frost
def count is Int = len([1, 2, 3])
count
#= {result: 3}
```

A `def` is a statement (see [`lang.overview`]).
It appears only at the top level of a script, in a `do` block (see [`lang.expressions`]), or in a lambda's block body (see [`lang.functions`]).
`export def` binds its names and also exports them; see [`lang.modules`].

### Evaluation

A `def` evaluates its value once, when the script reaches it, and then matches the pattern against that value.
It runs even if nothing reads its name, so its effects and errors still happen:

```frost
def logged = print('ran')
def failed = 1 % 0
'unreached'
#= {raises: 'by zero', printed: ['ran']}
```

If the value does not match the pattern, the `def` raises an error; see [`lang.patterns`].

### A definition must bind a name

A `def` pattern must bind at least one name; its other parts may be discards.
So `def _ = f()` is rejected, and so are `def [_, 1] = xs` and `def [] = xs`.
A value pattern only compares, so `def (x) = 1` binds no name and is rejected too.
To run an expression only for its effect, write the expression on its own line, without `def`.

### Defining a function

A named function is defined with `defn`, or with `def` and a lambda (see [`lang.functions`]):

```frost
defn add(x, y) -> x + y

def mul = fn x, y -> x * y

[add(1, 2), mul(2, 3)]
#= {result: [3, 6]}
```

`def` followed by a parameter list is rejected; write `defn` instead:

```rejected-frost
def add(x, y) -> x + y
```

## No reassignment

Once a name is bound, it keeps its value to the end of its scope.
`=` appears only in a `def`.
(Values never change either; see [`lang.overview`].)
To get an updated value, bind it to a new name:

```frost
def count = 1
def next_count = count + 1
[count, next_count]
#= {result: [1, 2]}
```

Assigning to a name that is already bound is rejected:

```rejected-frost
def count = 1
count = count + 1
```

## Scope

Scope is lexical: a name refers to the binding that is visible where the name is written.
These are the scopes, each nested inside the one around it:

| Scope | Its bindings |
|---|---|
| The script's top level | Its `def`, `defn`, and `export` definitions |
| A `do` block | Its `def` and `defn` definitions |
| A lambda | Its parameters, its rest parameter, a named lambda's function name, and the definitions in its block body |
| A `match` arm | Its pattern's bindings, which its guard and its result can read |

Around the top level are two more scopes: the names the host provides, and around those, the globals (see [`lang.overview`]).
A binding is visible in every scope nested inside its own.

### Names that are not defined

Reading a name that has no binding is a compile error, so the script does not run at all (see [`lang.errors`]).
This holds wherever the name is written, even in code that would never run, such as an `if` branch not taken, a lambda never called, or a skipped operand of `and` or `or`.
For example, this script is rejected, though the branch never runs:

```rejected-frost
if false: missing
else: 2
```

### No forward references

A name is bound only from its definition on.
Before its definition, the name refers to an outer binding of the same name if there is one (see Shadowing, below), and otherwise is not defined.
This holds even in a lambda body that runs only after the later definition:

```rejected-frost
def f = fn -> later
def later = 5
f()
```

A `def`'s own names are not yet bound inside its value.
So `def x = x` is rejected when there is no outer `x`, and so is `def [a, b] = [1, a]`.
How a function calls itself is described in [`lang.functions`].

## Redefinition

A name may be bound only once in each scope.
A second `def`, `defn`, or `export def` of the same name in the same scope is rejected, even with the same value:

```rejected-frost
def x = 1
def x = 1
```

This is checked before the script runs, so it applies to code that never runs too.
It also applies to the names in one pattern ([`lang.patterns`]) and in one parameter list ([`lang.functions`]).

A lambda's parameters, its rest parameter, and a named lambda's function name are in the same scope as its block body.
So the block body cannot define those names again:

```rejected-frost
def f = fn x -> {
    def x = x + 1
    x
}
```

A `do` block opens a new scope, so it may bind those names again, whether it is the whole body or nested inside it.
So may a nested lambda.
Here the body is a `do` block:

```frost
def f = fn x -> do {
    def x = x + 1
    x
}

f(1)
#= {result: 2}
```

## Shadowing

When an inner scope binds a name that an outer scope has already bound, the inner binding shadows the outer one.
The shadow begins at its definition and ends with the inner scope.
Before and after that, the name refers to the outer binding, unchanged.
The shadow's own value may read the name it shadows:

```frost
def x = 1

def inner = do {
    def before = x
    def x = x + 1
    [before, x]
}

[inner, x]
#= {result: [[1, 2], 1]}
```

A lambda captures the binding that is visible where the lambda is written.
So a lambda created before a shadow keeps the outer binding (see [`lang.functions`]):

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

### Shadowing globals

A global is an ordinary name in the scope around the top level, so any binding may shadow it.
As with any shadow, its value may use the global it shadows, for example to wrap it:

```frost
def len = fn xs -> len(xs) * 2

len([1, 2, 3])
#= {result: 6}
```

Shadowing changes only the script's own reads of the name.
The modules the script imports still read the global (see [`lang.modules`]).
The globals keep their behavior too, even one that calls another global.
For example, [`global@curry`] calls [`global@call`], and it works the same when a script shadows `call`:

```frost
def call = fn ...ignored -> 'mine'
def add1 = curry($($1 + $2), 1)

[add1(2), call(1)]
#= {result: [3, 'mine']}
```

A type name such as `String` is not a global but a contextual keyword.
Binding one is allowed, but it draws a warning (see [`lang.lexical`]).

## Unused bindings

A binding that nothing reads draws a warning; see [`lang.errors`].
