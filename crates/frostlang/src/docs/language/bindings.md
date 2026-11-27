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

A `def` pattern may have a type constraint, as in a `match` arm:

```frost
def count is Int = len([1, 2, 3])
count
#= {result: 3}
```

A `def` pattern cannot have a guard (an `if:` condition after the pattern); only a `match` arm may have one.

Each definition can read every binding made before it:

```frost
def a = 1
def b = a + 1
def c = a + b
[a, b, c]
#= {result: [1, 2, 3]}
```

A name can be bound to a value of any type, including `null`.
A name bound to `null` is still bound, and reading it gives `null`:

```frost
def nothing = null
[nothing, nothing or 'fallback', type(nothing)]
#= {result: [null, 'fallback', 'Null']}
```

A `def` is a statement, not an expression (see [`lang.overview`]).
It can appear at the top level of a script, in a `do` block (see [`lang.expressions`]), and in a lambda's block body (see [`lang.functions`]).
It cannot appear where an expression is expected, such as inside parentheses or as an `if` branch.
To use a `def` there, put it in a `do` block.

`export def` binds its names and also exports them; see [`lang.modules`].

### Evaluation

A `def` evaluates its value once, at the point where the `def` runs.
Then it matches the pattern against that value.
Reading the name later does not evaluate the value again:

```frost
def x = do {
    print('computing')
    5
}
[x, x, x]
#= {result: [5, 5, 5], printed: ['computing']}
```

Definitions run in the order they are written, mixed with the expressions around them:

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

If evaluating the value raises an error, the `def` raises it too.
The name is not bound, and the code after the `def` does not run (to catch an error, see [`lang.errors`]):

```frost
def x = error('boom')
print('after')
x
#= {raises: 'boom', printed: []}
```

A `def` runs only when the script reaches it.
So a `def` inside a `do` block in an `if` branch that is not taken raises nothing.
A `def` runs even if nothing reads its name, so its effects and errors still happen:

```frost
def logged = print('ran')
def failed = 1 % 0
'unreached'
#= {raises: 'by zero', printed: ['ran']}
```

If the value does not match the pattern, the `def` raises an error; see [`lang.patterns`].

### A definition must bind a name

A `def` pattern must bind at least one name.
So `def _ = f()` is rejected.
So is any other pattern that binds no name, such as `def [_, 1] = xs` or `def [] = xs`.
A value pattern binds no name either: `def (x) = 1` only compares the value with `x`.
To run an expression only for its effect, write the expression on its own line, without `def`.

A pattern needs only one name; its other parts may be discards:

```frost
def [a, _] = [1, 2]
a
#= {result: 1}
```

The abbreviated-lambda placeholders, `$`, `$1` to `$9`, and `$$`, cannot be bound by a `def`; see [`lang.functions`].

### Line breaks in a definition

A `def` needs a pattern, then `=`, then a value.
A line break cannot come right after `def`, right before `=`, or right after `=`.
Inside brackets, line breaks may appear freely, so a bracketed pattern or value may span several lines.
The general rules for line breaks, and their few exceptions inside brackets, are in [`lang.lexical`].

### Defining a function

A named function is defined with `defn`, or with `def` and a lambda:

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

`defn`, and how a function calls itself, are described in [`lang.functions`].
For `export defn`, see [`lang.modules`].

## No reassignment

Once a name is bound, it keeps its value to the end of its scope.
There is no assignment: `=` appears only in a `def`.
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

An inner scope may also bind the same name again, which shadows the outer binding (see Shadowing, below).

Frost has none of the usual alternatives to `def` and assignment:

- There is no `let`, `var`, `const`, or `:=`; write `def`.
- There is no compound assignment such as `+=`, and no increment or decrement operator such as `++`; bind the result to a new name.
- There is no multiple assignment such as `a, b = 1, 2`; take a value apart with a pattern instead: `def [a, b] = [1, 2]`.
- There is no `add(x, y) = x + y` form; define a function with `defn` or with `def` and a lambda.
- There is no assignment to an element or an entry, such as `xs[0] = 1` or `m.key = 2` (see [`lang.types`]).

`const` is not a keyword.
[`global@const`] is an ordinary global function:

```frost
def five = const(5)
five()
#= {result: 5}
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

Around the top level are two more scopes (see [`lang.overview`]).
The first holds the names that the host, the application running the script, provides.
Around that are the globals.
An `if` branch is an expression, not a scope.
A `do` block in a branch is its own scope, as it is anywhere.

A binding is visible from its definition to the end of its scope, including every scope nested inside:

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

A binding is not visible after its scope ends, or in a sibling scope.
For example, a name defined in a `do` block cannot be read after the block.
A lambda's parameters and body bindings cannot be read outside the lambda.
A `match` arm's bindings cannot be read in another arm or after the `match`.

A lambda can keep a binding from a `do` block alive after the block ends, by capturing it (see [`lang.functions`]):

```frost
def get = do {
    def secret = 'inner'
    fn -> secret
}

get()
#= {result: 'inner'}
```

### Names that are not defined

Reading a name that has no binding is an error.
It is found before the script runs, so the script does not run at all (see [`lang.errors`]).
It is found wherever the name is written, even in code that would never run.
That includes an `if` branch not taken, a lambda never called, and a skipped operand of `and` or `or`.
It also includes a `match` arm's guard (`if: cond`), a value pattern (`(expr)`), a computed key (`{[k]: v}`), and an interpolation (`${...}`).
For example, this script is rejected, though the branch never runs:

```rejected-frost
if false: missing
else: 2
```

A field name, as in `m.foo`, is not a name lookup, so `foo` need not be bound (see [`lang.expressions`]).
The discard `_` is not a binding, so reading `_` is rejected like reading any name that is not defined (see [`lang.lexical`]).

### No forward references

A name is bound only from its definition on.
Before its definition, a use of the name refers to an outer binding of the same name, if there is one (see Shadowing, below).
If there is none, the name is not defined.
This holds at the top level, in a block, and even in a lambda body that runs only after the later definition:

```rejected-frost
def f = fn -> later
def later = 5
f()
```

Define `later` before `f` instead.

A `def`'s own names are not yet bound inside its value.
So `def x = x` is rejected when there is no outer `x`, and so is `def [a, b] = [1, a]`.
How a function calls itself is described in [`lang.functions`].

The value of `def x = ...` may itself contain an inner scope that binds its own `x`, such as a `do` block or a lambda with a parameter named `x`:

```frost
def x = do {
    def x = 5
    x + 1
}

x
#= {result: 6}
```

## Redefinition

A name may be bound only once in each scope.
A second `def`, `defn`, or `export def` of the same name in the same scope is rejected.
This holds even when both values are the same:

```rejected-frost
def x = 1
def x = 1
```

To get a new value, bind a new name, or bind the name again in an inner scope (see Shadowing, below).
The rule is checked before the script runs, so it applies to code that never runs too.
It also applies to the names in one pattern ([`lang.patterns`]) and in one parameter list ([`lang.functions`]).

A lambda's parameters, its rest parameter, and a named lambda's function name are in the same scope as its block body.
So the block body cannot define those names again:

```rejected-frost
def f = fn x -> {
    def x = x + 1
    x
}
```

A `do` block opens a new scope, so it may bind those names again, whether the `do` block is the whole body or nested inside it.
So may a nested lambda.
Here the body is a `do` block, which is accepted:

```frost
def f = fn x -> do {
    def x = x + 1
    x
}

f(1)
#= {result: 2}
```

In the same way, a `do` block in a `match` arm's result may bind the arm's names again:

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

The discard `_` may appear any number of times, since it binds nothing ([`lang.patterns`]).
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

When an inner scope binds a name that an outer scope has already bound, the inner binding shadows the outer one.
Inside the inner scope, the name refers to the inner binding.
After the inner scope ends, the outer binding is visible again, unchanged.
Shadowing works at any nesting depth, and the inner value need not have the same type as the outer one:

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
Before that point, the inner scope reads the outer binding.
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

Parameters, rest parameters, named lambdas' function names, and `match` arm bindings shadow outer names in the same way as `def`:

```frost
def x = 'outer'
def f = fn x -> x
def g = fn ...x -> x
def h = fn x() -> type(x)
def r = match 'arm' {
    x => x,
}

[f('param'), g(1, 2), h(), r, x]
#= {result: ['param', [1, 2], 'Function', 'arm', 'outer']}
```

### Shadowing globals

A global is an ordinary name in the scope around the top level.
Any binding may shadow it: a `def`, `defn`, or `export def`, a parameter, a named lambda's function name, or a `match` arm binding.
The shadow ends with its scope, and after that the global is visible again:

```frost
def inner = do {
    def type = 5
    type + 1
}

[inner, type(1)]
#= {result: [6, 'Int']}
```

A shadow's value may read the global it shadows:

```frost
def len = fn xs -> len(xs) * 2

len([1, 2, 3])
#= {result: 6}
```

The usual rules still apply: for example, the top level may define `len` only once.

A shadow replaces the global for every read of the name in its scope.
So a shadowed [`global@print`] does not print:

```frost
def print = $('kept: ' + $)

print('hello')
#= {result: 'kept: hello', printed: []}
```

Shadowing changes only the script's own reads of the name.
The modules the script imports still read the global.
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
