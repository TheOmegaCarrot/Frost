# Lexical structure

How Frost reads source text: the characters it accepts, comments, whitespace, where line breaks
end statements and where they do not, the separators `;` and `,`, and the names and keywords a
script is written with.

## Source text

Frost source is UTF-8 text.
Every name, keyword, operator, and punctuation mark is ASCII.
Non-ASCII text may appear only inside Strings and comments
(see [`lang.types.text`] for Strings).
A non-ASCII character anywhere else is a compile error.

A few ASCII characters are also errors outside Strings and comments:
the backtick, `~`, `&`, `^`, and `\`.
`!` is used only in `!=`, so `!x` is an error; write `not x`.
`?` is used only to mark an optional key in a Map pattern (see [`lang.patterns`]).
Control characters are errors too, except the whitespace and line break characters described
below.

A byte order mark (U+FEFF) is not skipped.
Outside a String or a comment it is an error, even at the start of a file, so save the file as
UTF-8 without one.

### Lookalike characters

A lookalike character is a non-ASCII character that looks like one of Frost's ASCII characters.
Text pasted from a word processor or a web page often holds them.
Each one is an error.
Write the ASCII form instead:

- straight quotes, `'` or `"`, for curly quotes;
- `!=`, `<=`, `>=`, `->`, `=>`, `*`, and `/` for the matching typographic signs, such as the
  not-equal sign or the multiplication sign;
- `-` for a minus sign, an en dash, or an em dash, and `...` for an ellipsis character;
- `fn` for the Greek letter lambda (see [`lang.functions`]);
- a plain space for a no-break space, a thin space, or another non-ASCII space;
- nothing for a zero-width character: delete it.

## Comments

A comment starts with `#` and runs to the end of its line.
It is the only kind of comment; there are no block comments.
Code before the `#` on the same line runs as usual, and no space is needed before the `#`:

```frost
def x = 1 # code before a comment runs
def y = 2# no space is needed
# def x = 3
x + y
#= {result: 3}
```

A comment may hold any text.
Quotes in a comment open no String, and brackets in it need no match.
A comment on the last line needs no line break after it.

The comment is ignored, but the line break after it still ends the line.
So a comment may end any line of code.
A line that holds only a comment counts as a blank line.
It may stand anywhere a blank line may: inside brackets, between `if` branches, between `match`
arms, inside parameter lists and patterns, after `->`, and between continuation lines
(see Continuation lines, below).

A script may begin with a shebang line, such as `#!/usr/bin/env frost`.
It starts with `#`, so it is an ordinary comment:

```frost
#!/usr/bin/env frost
1
#= {result: 1}
```

A `#` inside a String of any form is text, not a comment:

```frost
[
    '#',
    "a # b",
    R'(# c)',
    $'${1}#',
    '''
        # d
        ''',
]
#= {result: ['#', 'a # b', '# c', '1#', '# d']}
```

A comment hides everything after it on its line, including a closing bracket or the value of a
definition.
So an [interpolation](frost:lang.types.text) cannot hold a comment: the `#` would hide the closing
brace and quote.

`//` and `/* ... */` are not comments.
A comment always starts with `#`:

```rejected-frost
// a note
def q = 7 // 2
```

Frost has no `//` operator either: `/` on two Ints already gives an Int (see [`lang.operators`]).

`--` is not a comment.
It is two `-` operators (see [`lang.operators`]).
A line that starts with `-- a note` reads as `-(-a)` followed by `note`, which is an error.
After an operand, `x -- note` reads as `x - (-note)`.
If `note` is defined, it runs and subtracts `-note`, with only a warning.

## Whitespace

Whitespace is a space or a tab.
A form feed, and a carriage return that is not followed by a line feed, are whitespace too.
Whitespace separates tokens and has no other meaning.
A run of it means the same as one space, and indentation means nothing:

```frost
    def a = 1
def b    =    2
        a + b
#= {result: 3}
```

Indentation does not make a block.
Statements indented under a lambda's `->` are not its body.
A body with statements goes in braces (see [`lang.functions`]):

```rejected-frost
defn f(a) ->
    def y = a
    y
```

Write it as `defn f(a) -> { def y = a; y }`, or with the statements on separate lines inside the
braces.
In the same way, an `if` branch is one expression, and statements indented under its `:` do not
form a branch.
Several statements go in a `do` block (see [`lang.expressions`]).

A form feed and a lone carriage return are not line breaks.
Statements separated only by one of them are on the same line, so they need a `;` between them
(see Semicolons, below).
Other characters that look like whitespace are errors: the vertical tab (U+000B), and the
non-ASCII spaces and zero-width characters listed under Lookalike characters, above.

### Spaces between tokens

A space is needed only between two words, such as a keyword and a name.
`def x` binds `x`, but `defx` is a single name.
Operators and punctuation separate themselves, so no space is needed around them.
A bracket next to a keyword separates it, as a space would.
All of these are valid, though spaces make them easier to read:

```frost
def f=fn(x)->x+1
[f(1), true and(false), not(false), (null)or(3), if(true):1 else:2, do{5}]
#= {result: [2, false, true, 3, 1, 5]}
```

A decimal number ends where its digits end, so a keyword may touch it: `1or 2` is `1 or 2`.
A number in another base, such as `0xff`, runs to the end of its word instead
(see [`lang.types.numbers`]).
So `0xff or 1` needs its space: in `0xffor 1`, the `o` is read as part of the number, which is an error.

A space may come before a call's `(` ([`lang.expressions`]) or an index's `[`
([`lang.types.collections`]); it is still a call or an index.
Spaces are also allowed around a `.`.
This example has a space before a call's `(`, before an index's `[`, and around a `.`:

```frost
def m = {k: 7}
[(fn x -> x + 1) (1), [7, 8] [0], m . k]
#= {result: [2, 7, 7]}
```

A line break, though, does stop a call or an index (see Line breaks, below).
The only other case is `$(`: a `$` directly before `(` is not a call (see Placeholders, below).

Operator characters with a space between them are separate tokens.
`< =` is `<` followed by `=`, never `<=`, and `* *` is two `*` (see [`lang.operators`]).

## Line breaks

A line break is a line feed (LF) or a carriage return followed by a line feed (CRLF).
The two mean the same, and one script may mix them.
The last line of a script needs no line break after it.
Blank lines are ignored.
Inside a String, line breaks follow the String's form (see [`lang.types.text`]).

A line break ends a statement:

```frost
def a = 1
def b = a + 1

[a, b]
#= {result: [1, 2]}
```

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
For example:

```frost
def xs = [
    1, 2,

    3,
]

def n = len(
    xs
)

def ok = (n > 1
    and
    n < 5)

[xs, n, ok]
#= {result: [[1, 2, 3], 3, true]}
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

A missing closing bracket makes the lines after it read as more of its contents.
So the error is reported on a later line.
Here the second line reads as another argument of the first call:

```rejected-frost
print(len([1])
print(2)
```

### Continuation lines

A line that starts with `.`, `@`, or `->` continues the line before it, as if the two lines were
joined.
None of the three can begin an expression, so such a line cannot be a statement of its own.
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

Blank lines and comment lines may stand between continued lines.
Indentation does not matter: a continuation line at the left margin still continues.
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

Because the lines read as joined, a continued `.` or `@` attaches exactly where it would on a
single line: to the operand directly before it.
This is because `.` and `@` bind tighter than the prefix and binary operators
(see [`lang.operators`]).
So after `1 + xs`, a continued `@ len()` threads only `xs`:

```frost
def xs = [1, 2, 3]
1 + xs
    @ len()
#= {result: 4}
```

After an `if`, a continued `.k` attaches only to the `else` branch's expression.
After a lambda with an expression body, a continuation extends the body.
After a definition, it extends the definition's value.
So here `pick(true)` returns the whole Map, while `pick(false)` returns `2`:

```frost
defn pick(c) -> if c: {k: 1} else: {k: 2}
    .k

[pick(true), pick(false)]
#= {result: [{k: 1}, 2]}
```

To continue a whole expression, wrap it in parentheses first.

After an `@` and its callee, a continued `.` extends the callee.
So the lines `3 @ lib` and `.double()` read as `3 @ lib.double()`:

```frost
def lib = {double: fn x -> x * 2}
3 @ lib
    .double()
#= {result: 6}
```

A lambda with a block body ends at its `}` (see [`lang.functions`]).
So a continuation after it applies to the lambda, not to the body's value:

```frost
def kind = fn -> { [1, 2] }
    @ type()
kind
#= {result: 'Function'}
```

A `defn` whose body is a block also ends at its `}`.
Unlike `def name = fn ...`, a `defn` has no value expression after the `}` to extend.
So a continuation line after it has nothing to continue, and is an error:

```rejected-frost
defn pair() -> { [1, 2] }
    @ len()
```

A continuation may also extend a `match`'s value or an `if`'s condition.
The `{` or `:` then follows on the continued line:

```frost
def m = {items: [1, 2]}

def size = if m
    .items
    @ len() > 1: 'many' else: 'few'

def first = match m
    .items { [a, _] => a, _ => null }

[size, first]
#= {result: ['many', 1]}
```

A continued chain ends like any statement: another statement on its last line needs a `;`.

A continuation line needs a line before it to continue.
One at the start of a script or a block, or after a `;`, is an error.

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

In the same way, a line that starts with a `.` and a digit, such as `.5`, begins a Float, not a
continuation:

```frost
def a = 1
.5
#= {result: 0.5}
```

A line that ends in `.` or `@` does not continue onto the next line outside brackets.
The `.` or `@` must start the continued line instead.
Inside brackets, an `@` may end a line, but a `.` may not.

A backslash at the end of a line does not continue it, as it would in Python or a shell.
It is an error:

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
Inside brackets, a `(` or `[` at the start of a line does not call or index what comes before it,
and is an error.
In a list, such as an Array, it reads as a new item with its comma missing.

## Semicolons

A `;` ends a statement, as a line break does, so several statements may share a line:

```frost
def a = 1; def b = 2; a + b
#= {result: 3}
```

Two statements on one line need a `;` between them.
Semicolons and line breaks mix freely, in a block as at the top level.
A `;` may come before the first statement, after the last, or after a statement that a line break
also ends.
Several may follow one another.
None of these changes anything:

```frost
;
def a = 1;; def b = 2;
do { ; def c = 3; a + b + c; }
#= {result: 6}
```

A `;` ends whatever expression comes before it, such as a lambda's single-expression body or an
`if` without `else`.
So the next statement may follow on the same line:

```frost
def f = fn x -> x + 1; f(2)
#= {result: 3}
```

For the same reason, an `else` after a `;` would start a new statement, and no statement can
start with `else`.
`if true: 1; else: 2` is an error; write `if true: 1 else: 2`.

A `;` separates statements and nothing else.
It is an error between a call's arguments, Array elements, Map entries, or `match` arms; use `,`
there.
It is also an error where it would leave something unfinished, such as directly inside parentheses, in a
`match` arm's result, in an interpolation, or right after `=`.
A `do` block in one of those places may still use `;` between its statements.
Semicolons are not statements: a `do` block that holds only semicolons is empty, which is an error
(see [`lang.expressions`]).

## Commas

A `,` separates the items of a list: Array elements, Map entries, a call's arguments, parameters,
pattern elements and entries, and `match` arms.
Items need commas even on separate lines; a line break does not separate them:

```rejected-frost
[
    1
    2
]
```

### Trailing commas

A trailing comma may follow the last item wherever another item could follow it: the last Array
element, Map entry, argument, parenthesized parameter, Array or Map pattern element, or `match`
arm.
It adds no item:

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

A trailing comma does not change a function's arity.
Here `one` still takes exactly one argument, so calling it with two raises an error:

```frost
defn one(x,) -> x

one(1, 2)
#= {raises: 'expects 1'}
```

A trailing comma is an error where no item could follow it:

- after a rest parameter or a rest binding, which must come last;
- after parameters written without parentheses, as in `fn x, -> x`;
- in a list with no item before it: `[,]`, `{,}` (an empty Map is written `{}`), `f(,)`, and
  `fn (,) -> 1`;
- in `xs @ f(,)`, since the threaded value does not count as an item in the list;
- twice in a row, as in `[1, 2,,]`, or first, as in `[, 1]`;
- in an index, an interpolation, or an abbreviated lambda's `$(...)` ([`lang.functions`]), since
  each holds one expression, not a list;
- in parentheses around an expression, as in `(1,)`: Frost has no tuples, so use an Array.

## Names

A name is made of ASCII letters, digits, and `_`, and does not start with a digit.
It may start with `_`, and it may be of any length.
Names are case-sensitive: `x` and `X` are different names.

```frost
def _x = 1
def x1 = 2
def X1 = 3
def snake_case_name_9 = 4
[_x, x1, X1, snake_case_name_9]
#= {result: [1, 2, 3, 4]}
```

A name may start with, end with, or contain a keyword.
The longest word is read, so `define` is a name, not `def` followed by `ine`:

```frost
def define = 1
def iffy = 2
def undo = 3
def not_null = 4
[define, iffy, undo, not_null]
#= {result: [1, 2, 3, 4]}
```

A name holds no other characters.
A word that starts with a digit is a number, not a name: `1x` is the number `1` next to the name
`x`, which is an error.
A `-` between names is subtraction, so `my-name` is `my` minus `name`:

```frost
def my = 5
def name = 2
my-name
#= {result: 3}
```

`?` and `!` cannot appear in a name, and a name has no `$` sigil: write `count`, not `$count`.
A non-ASCII letter in a name is an error (see Source text, above).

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

Keywords are lowercase and case-sensitive.
`True`, `NULL`, and `None` are ordinary names, and are not defined unless bound.

A keyword is never a name.
It cannot be bound by a definition or a pattern, or name a parameter or a function.
It cannot follow a `.` as a field name, or stand as a shorthand Map entry, as `name` does in
`{name}`.
It cannot be a Map entry's key or a Map pattern's key written without brackets:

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
`Nonnull`, are contextual keywords.
They have a special meaning only after `is`, in a type constraint (see [`lang.patterns`]).

Elsewhere they are ordinary names.
They are valid as bindings, but a poor choice.
A pattern that is only a type name binds it: `String => ...` binds the value to the name `String`,
and tests no type.
A field name or a Map key that is a type name is ordinary text.

```frost
[
    match 'hi' { String => String },
    match 'hi' { s is String => 'a String' },
    {Int: 1}.Int,
]
#= {result: ['hi', 'a String', 1]}
```

Binding a type or category name, anywhere a name is bound, gives a warning
(see [`lang.errors`]).
To test a type without binding, write `_ is String`.
For the rules on type names after `is`, see [`lang.patterns`].

### Words that are ordinary names

Some words that other languages reserve are ordinary names in Frost.
`map`, `filter`, `reduce`, `each`, `import`, `imported`, and `const` are globals
([`global@map`], [`global@filter`], [`global@reduce`], [`global@each`], [`global@import`],
[`global@imported`], [`global@const`]).
A global is a name every script has (see [`lang.overview`]), and a binding may shadow it like any
other name (see [`lang.bindings`]).
Here the parameter `map` shadows the global inside `twice` only:

```frost
defn twice(map) -> map * 2

[twice(3), [1] @ map($($ + 1))]
#= {result: [6, [2]]}
```

Many words that other languages use for statements and values are ordinary names in Frost, with
no meaning of their own.
Among them are `let`, `var`, `return`, `for`, `foreach`, `while`, `with`, `init`, `try`, `throw`,
`then`, `end`, `in`, `function`, `self`, and `nil`:

```frost
def let = 1
def with = 2
def return = fn x -> x + let + with
return(1)
#= {result: 4}
```

Used as a statement word, as in `let x = 1` or `return x`, such a word is an error.
Bind a name with `def` (see [`lang.bindings`]); a function's value is the value of its body
(see [`lang.functions`]).

### String prefixes

`x` and `R` are ordinary names, except where a literal starts with them.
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
