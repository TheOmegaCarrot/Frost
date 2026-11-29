# Lexical structure

How Frost reads source text: its characters, comments, whitespace, line breaks, the separators
`;` and `,`, and names and keywords.

## Source text

Frost source is UTF-8 text.
Every name, keyword, operator, and punctuation mark is ASCII.
Non-ASCII text may appear only inside Strings and comments
(see [`lang.types.text`] for Strings).
A non-ASCII character anywhere else is a compile error.

A few ASCII characters are also errors outside Strings and comments:
the backtick, `~`, `&`, `^`, and `\`.
So are control characters, except the whitespace and line break characters described below.

A byte order mark (U+FEFF) is an error even at the start of a file, so save files as UTF-8
without one.

## Comments

A comment starts with `#` and runs to the end of its line.
No space is needed before the `#`:

```frost
def x = 1 # a comment
def y = 2# also a comment
x + y
#= {result: 3}
```

A line that holds only a comment counts as a blank line.
A script may begin with a shebang line, such as `#!/usr/bin/env frost`, which is an ordinary
comment.

`//` and `/* ... */`, comment markers in other languages, are rejected:

```rejected-frost
// a note
def q = 7 // 2
```

`--` is two `-` operators, so `x -- note` subtracts `-note` (see [`lang.operators`]).

## Whitespace

Whitespace is a space or a tab.
A form feed, and a carriage return not followed by a line feed, are whitespace too, not line
breaks.
Whitespace separates tokens and has no other meaning.
In particular, indentation does not make a block.
Statements indented under a lambda's `->` are not its body:

```rejected-frost
defn f(a) ->
    def y = a
    y
```

A body with statements goes in braces: `defn f(a) -> { def y = a; y }`, or with the statements on
separate lines inside the braces (see [`lang.functions`]).
In the same way, an `if` branch is one expression; several statements go in a `do` block
(see [`lang.expressions`]).

### Spaces between tokens

A space is needed only between two words, such as a keyword and a name: `def x` binds `x`, but
`defx` is a single name.
Operators, punctuation, and brackets separate tokens on their own.
All of these are valid, though spaces make them easier to read:

```frost
def f=fn(x)->x+1
[f(1), true and(false), not(false), (null)or(3), if(true):1 else:2, do{5}]
#= {result: [2, false, true, 3, 1, 5]}
```

A space may come before a call's `(` or an index's `[`, and around a `.`:

```frost
def m = {k: 7}
[(fn x -> x + 1) (1), [7, 8] [0], m . k]
#= {result: [2, 7, 7]}
```

A line break, though, stops a call or an index (see Line breaks, below).

Operator characters with a space between them are separate tokens: `< =` is `<` followed by `=`,
never `<=`.

## Line breaks

A line break is a line feed (LF) or a carriage return followed by a line feed (CRLF); one script
may mix them.
A line break ends a statement.

An expression may still span several lines in two ways.
Inside brackets, line breaks may appear freely (see Inside brackets, below).
Outside brackets, a line that starts with `.`, `@`, or `->` continues the line before it
(see Continuation lines, below).
Some constructs also allow other layouts, each described on its own page:
an `if` branch may start on the line after its `:`, and `elif` and `else` may start later lines
(see [`lang.expressions`]); a lambda's body may start on the line after its `->`
(see [`lang.functions`]); and a `match` arm's pattern may break lines around `is`, `|`, `as`, and
a guard (see [`lang.patterns`]).

### Inside brackets

Inside brackets, line breaks are ignored.
A line break may come before or after any item or comma, after an opening bracket, before a
closing one, and before or after an operator.
This holds inside `(...)`, `[...]`, and `$(...)`, and inside the braces of a Map literal, a Map
pattern, and a `match`'s arms.
A few parts must still stay on one line (see Parts that stay on one line, below).

```frost
def xs = [
    1, 2,

    3,
]

def n = len(
    xs
)

[xs, n]
#= {result: [[1, 2, 3], 3]}
```

To split a long expression outside brackets, wrap it in parentheses:

```frost
def total = (
    1 +
    2
    + 3
)
def ok = (total
    == 6)
[total, ok]
#= {result: [6, true]}
```

The braces of a block, as in a `do` block or a lambda's block body, are not brackets in this
sense.
Inside a block, a line break ends a statement again, even when the block itself is inside
brackets.
Parentheses inside the block let the lines run on once more:

```frost
[
    do {
        def a = (1 +
            2)
        a * 2
    },
]
#= {result: [6]}
```

Because a line that starts with `-` continues the expression inside brackets, a missing comma
before a negative element subtracts, with no error:

```frost
def n = 1
[
    n
    -1
]
#= {result: [0]}
```

### Continuation lines

A line that starts with `.`, `@`, or `->` continues the line before it, as if the two lines were
joined.
Here `.` and `@` lines continue `m`, and a `->` line continues a lambda's head:

```frost
def m = {items: [1, 2, 3, 4]}
m
    .items
    @ filter($($ % 2 == 0))
    @ map($($ * 10))
#= {result: [20, 40]}
```

```frost
def add = fn x, y
    -> x + y

add(1, 2)
#= {result: 3}
```

Blank lines may stand between continued lines, and indentation does not matter.
Here a comment line and a blank line stand inside the chain, and its last line starts at the
left margin:

```frost
def n = [1, 2, 3]
    # keep the odd ones

    @ filter($($ % 2 == 1))
@ len() # count them
n
#= {result: 2}
```

Because the lines read as joined, a continued `.` or `@` attaches where it would on a single
line: to the operand directly before it, since `.` and `@` bind tighter than the prefix and binary
operators (see [`lang.operators`]).
So after `1 + xs`, a continued `@ len()` threads only `xs`:

```frost
def xs = [1, 2, 3]
1 + xs
    @ len()
#= {result: 4}
```

In the same way, after an `if`, a continued `.k` attaches only to the `else` branch's expression.
After a lambda with an expression body, a continuation extends the body; after a definition, it
extends the definition's value.
So here `pick(true)` returns the whole Map, while `pick(false)` returns `2`:

```frost
defn pick(c) -> if c: {k: 1} else: {k: 2}
    .k

[pick(true), pick(false)]
#= {result: [{k: 1}, 2]}
```

To continue a whole expression, wrap it in parentheses first.

A continuation line at the start of a script or a block, or after a `;`, has no line to continue,
and is an error.

### Lines that do not continue

Outside brackets, a line break ends the statement wherever it falls.
A line that ends in the middle of an expression or a definition is an error.
This includes a line that ends in a binary operator, `and`, `or`, a prefix `-` or `not`, or `=`.
It also includes a line that starts with an operator that cannot begin an expression, such as
`+`, `==`, or `or`:

```rejected-frost
def total = 1 +
    2
def ok = total
    == 3
```

Wrap such an expression in parentheses, as shown under Inside brackets, above.

A line that can begin an expression starts a new statement.
It does not continue the line before it.
A line that starts with `(` does not call the value before it, a line that starts with `[` does
not index it, and a line that starts with `-` does not subtract from it:

```frost
def f = fn x -> x * 100
def g = f
(5)

def c = [7, 8]
[0]

def a = 10
def b = a
    - 1

[g(1), c, b]
#= {result: [100, [7, 8], 10]}
```

In the same way, a line that starts with `.` and a digit, such as `.5`, begins a Float, not a
continuation.

Outside brackets, a line that ends in `.` or `@` is an error: the `.` or `@` must start the
continued line instead.
Inside brackets, an `@` may end a line, but a `.` may not.

A backslash at the end of a line, as in Python or a shell, is an error, not a continuation:

```rejected-frost
def x = 1 + \
    2
```

### Parts that stay on one line

A definition's head stays on one line.
A line break is an error directly after `def`, `defn`, `export`, or an `as` in a `def`'s pattern,
between a `def`'s pattern and its `=`, and between a `defn`'s name and its `(`.

A `do` block's `{` and a `match`'s `{` stay on the line of what comes before them.
Inside brackets, the `{` may move to the next line:

```frost
(do
    { 1 })
#= {result: 1}
```

A few parts stay on one line even inside brackets.
A line break between them is an error:

- A `:` stays on the line of what comes before it: an `if` or `elif` condition and its `:`,
  `else` and its `:`, a Map entry's key and its `:`, a Map pattern entry's key and its `:`, and
  a guard's `if` and its `:`.
- A `.` and the field name after it.
- A lambda's head: `fn` and what follows it, and a named lambda's function name and its `(`.
  Parameters written without parentheses allow no line break before or after their commas.
  A `->` that starts the next line still continues the head (see Continuation lines, above).
- `...` and the name after it, in a rest parameter or a rest binding.
- A Map pattern's key and the `?` that marks it optional.
- A format String and its interpolations, which are single-line.

A call's `(` and an index's `[` must be on the same line as what they apply to.
Inside brackets, a `(` or `[` that starts a line is an error; in a list, such as an Array, it
reads as a new item with its comma missing.

## Semicolons

A `;` ends a statement, as a line break does.
Two statements on one line need a `;` between them:

```frost
def a = 1; def b = 2; a + b
#= {result: 3}
```

Semicolons and line breaks mix freely, in a block as at the top level.
Extra semicolons change nothing: one before the first statement, after the last, at the end of a
line, or several in a row:

```frost
;
def a = 1;; def b = 2;
do { ; def c = 3; a + b + c; }
#= {result: 6}
```

A `;` ends whatever expression comes before it, such as a lambda's single-expression body or an
`if` without `else`, so the next statement may follow on the same line:

```frost
def f = fn x -> x + 1; f(2)
#= {result: 3}
```

For the same reason, `if true: 1; else: 2` is an error: the `;` ends the `if`.
Write `if true: 1 else: 2`.

A `;` separates statements and nothing else.
It is an error between a call's arguments, Array elements, Map entries, or `match` arms; use `,`
there.
It is also an error where it would leave something unfinished, such as directly inside
parentheses, in a `match` arm's result, or right after `=`.
A `do` block in one of those places may still use `;` between its statements.

## Commas

A `,` separates the items of a list: Array elements, Map entries, a call's arguments, parameters,
pattern elements and entries, and `match` arms.
Items on separate lines still need commas:

```rejected-frost
[
    1
    2
]
```

### Trailing commas

A trailing comma may follow the last item wherever another item could follow it, and adds no
item:

```frost
defn add(a, b,) -> a + b

def [x, y,] = [1, 2]

[
    add(x, y,),
    {a: x, b: y,},
    match x { 1 => 'one', _ => 'other', },
    [1, 2] @ map($($ * 2),),
]
#= {result: [3, {a: 1, b: 2}, 'one', [2, 4]]}
```

A trailing comma is an error where no item could follow it: after a rest parameter or a rest
binding, after parameters written without parentheses (`fn x, -> x`), and in a list with no items
(`[,]`, `f(,)`).
In parentheses around one expression, as in `(1,)`, a comma is an error; for a tuple, use an
Array.

## Names

A name is made of ASCII letters, digits, and `_`, and does not start with a digit.
Names are case-sensitive: `x` and `X` are different names.
A `-` between names is subtraction, so `my-name` is `my` minus `name`:

```frost
def my = 5
def name = 2
my-name
#= {result: 3}
```

For how a name is bound, and where it is visible, see [`lang.bindings`].

### The discard `_`

`_` alone is the discard, not a name.
It cannot be read: `_` used as an expression is an error.
For the discard as a parameter, see [`lang.functions`]; in a pattern, see [`lang.patterns`].

### Keywords

These words are keywords:

| Keyword | Meaning |
|---|---|
| `and`, `or`, `not` | logical operators (see [`lang.operators`]) |
| `as` | whole-value binding in a pattern (see [`lang.patterns`]) |
| `def` | a definition (see [`lang.bindings`]) |
| `defn`, `fn` | a function definition and a lambda (see [`lang.functions`]) |
| `do`, `if`, `elif`, `else`, `match` | expressions (see [`lang.expressions`]) |
| `export` | an export (see [`lang.modules`]) |
| `is` | a type constraint in a pattern (see [`lang.patterns`]) |
| `true`, `false`, `null` | literal values (see [`lang.types`]) |

Keywords are case-sensitive: `True`, `NULL`, and `None` are ordinary names, not defined unless
bound.

A keyword is never a name: it cannot be bound, name a parameter or a function, or follow a `.` as
a field name.
Nor can it be a Map key, or a Map pattern key, written without brackets:

```rejected-frost
{if: 1}
```

Write such a key as a computed key, and read it with an index instead of `.`
(see [`lang.types.collections`] and [`lang.patterns`]):

```frost
def m = {['if']: 1}
m['if']
#= {result: 1}
```

### Type names

The type names `Null`, `Bool`, `Int`, `Float`, `String`, `Bytes`, `Array`, `Map`, `Function`,
and `Opaque`, and the type category names `Primitive`, `Numeric`, `Structured`, `Flat`, and
`Nonnull`, are contextual keywords: they have a special meaning only after `is`, in a type
constraint (see [`lang.patterns`]).

Elsewhere they are ordinary names.
Binding one is valid but gives a warning.
In particular, a pattern that is only a type name binds it: `String => ...` binds the value to
the name `String`, and tests no type.
To test a type without binding, write `_ is String`:

```frost
[
    match 'hi' { String => String },
    match 'hi' { _ is String => 'a String' },
]
#= {result: ['hi', 'a String']}
```

### Words that are ordinary names

Every word that is not a keyword, apart from `_`, is a name.
That includes globals such as `map` and `import`, which a binding may shadow like any other name
(see [`lang.bindings`]), and words that other languages reserve, such as `let`, `return`, `for`,
and `self`.

### String prefixes

`x` and `R` are ordinary names, except where a literal starts with them:
`x` directly before a quote begins a Bytes literal, and `R` directly before `'(` or `"(` begins a
raw String (see [`lang.types.text`]).
So `x'00ff'` is one Bytes literal, even where a name `x` is bound:

```frost
def x = 'a'
def R = 'b'
[x + R, type(x'00ff'), R'(raw)']
#= {result: ['ab', 'Bytes', 'raw']}
```

### Placeholders

`$`, `$1` to `$9`, and `$$` are placeholders.
They exist only inside an abbreviated lambda, `$(...)` (see [`lang.functions`]).

A `$` directly before `(` always begins an abbreviated lambda, never a call.
To call the placeholder `$`, put a space before the `(`:

```frost
def call_with_1 = $($ (1))
call_with_1($($ + 1))
#= {result: 2}
```

Without the space, `$($(1))` would nest one abbreviated lambda in another, which is an error.

## Punctuation

Each punctuation mark, and where it is documented:

| Mark | Use | Page |
|---|---|---|
| `#` | a comment | this page |
| `;` | ends a statement | this page |
| `,` | separates list items | this page |
| `( )` | grouping, a call's arguments, a parameter list | [`lang.expressions`], [`lang.functions`] |
| `[ ]` | an Array, an index, a computed key, an Array pattern | [`lang.types.collections`], [`lang.patterns`] |
| `{ }` | a Map, a block, a `match`'s arms, a Map pattern | [`lang.types.collections`], [`lang.expressions`], [`lang.patterns`] |
| `:` | an `if`, `elif`, or `else` branch; a Map entry's key; a Map pattern entry's key; a guard's `if:` | [`lang.expressions`], [`lang.types.collections`], [`lang.patterns`] |
| `=` | a definition | [`lang.bindings`] |
| `->` | a lambda's body | [`lang.functions`] |
| `=>` | a `match` arm's result | [`lang.expressions`] |
| `...` | a rest parameter or rest binding | [`lang.functions`], [`lang.patterns`] |
| `\|` | alternatives in a pattern | [`lang.patterns`] |
| `?` | an optional key in a Map pattern | [`lang.patterns`] |
| `$( )`, `$`, `$1` to `$9`, `$$` | an abbreviated lambda and its placeholders | [`lang.functions`] |
| `'`, `"`, `'''`, `"""`, `$'`, `$"`, `R'(`, `R"(`, `x'`, `x"` | String, multiline String, format String, raw String, and Bytes literals | [`lang.types.text`] |

For the operators, `.` and `@` among them, see [`lang.operators`].
