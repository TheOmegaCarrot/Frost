# Lexical structure

How Frost reads source text: the characters it accepts, comments, whitespace, where line breaks
end statements and where they do not, the separators `;` and `,`, and the names and keywords a
script is written with.

## Source text

Frost source is UTF-8 text.
Non-ASCII text may appear only inside Strings and comments
(see [`lang.types.text`] for Strings).
Every name, keyword, operator, and punctuation mark is ASCII.

A non-ASCII character anywhere else is a compile error, which gives the character's code point, as
in "unexpected character ... (U+00E9)".
A non-ASCII letter in a name gets the help "Frost names use only ASCII letters, digits, and `_`".

A byte order mark (U+FEFF) is not skipped.
At the start of a file, it is an error whose help says to save the file as UTF-8 without one.
Anywhere else, it is an invisible character, also an error.

Some ASCII characters have no use outside Strings and comments.
Each is an error naming the character, as in "unexpected character `~`":

- the backtick, `` ` ``, an "unexpected backtick" error whose help shows a format String;
- `~`, `&`, `^`, and `\`;
- `!`, except as part of `!=`;
- `?`, except where it marks an optional key in a Map pattern (see [`lang.patterns`]);
- a control character, such as U+0000, U+001B, or U+007F, which the error gives by its code
  point, as in "unexpected character U+0001", with no help. The tab, the form feed, and the
  carriage return are whitespace, the line feed is a line break, and the vertical tab gets help
  (see Whitespace and Line breaks, below).

Where another language gives one of these a meaning, the help names Frost's way to write it.
For example, `!x` gets help naming `not`.
A `\` ending a line is covered under Continuation lines, below.

### Lookalike characters

A lookalike character is a non-ASCII character that looks like one of Frost's ASCII characters.
Text pasted from a word processor or a web page often holds them.
Each is an error, and the help names what to write instead.
For an operator's lookalike, the help reads "Frost's operators are ASCII; write `!=`", with the
operator to write:

| Character | Code point | Help |
|---|---|---|
| Curly quotes | U+2018, U+2019, U+201C, U+201D | Frost Strings use straight quotes, `'` or `"` |
| Not-equal sign | U+2260 | write `!=` |
| Less-than-or-equal sign | U+2264 | write `<=` |
| Greater-than-or-equal sign | U+2265 | write `>=` |
| Rightwards arrow | U+2192 | write `->` |
| Rightwards double arrow | U+21D2 | write `=>` |
| Multiplication sign | U+00D7 | write `*` |
| Division sign | U+00F7 | write `/` |
| Minus sign, en dash, em dash | U+2212, U+2013, U+2014 | write `-` |
| Horizontal ellipsis | U+2026 | write `...` |
| Greek small letter lambda, before parameters and `->` or `.` | U+03BB | a lambda is written `fn x -> ...` |
| No-break space, thin space, and other non-ASCII spaces | U+00A0, U+2009, and others | this is not a plain space; replace it with one |
| Zero-width characters | U+200B, U+200C, U+200D, U+2060, and U+FEFF after the start | this character is invisible; delete it |

A non-ASCII symbol with no ASCII counterpart, such as a snowman (U+2603), gets no help.

## Comments

A comment starts with `#` and runs to the end of its line.
It is the only kind of comment; there are no block comments.
Code before the `#` on the same line runs as usual.
No space is needed before the `#`:

```frost
def x = 1 # code before a comment runs
def y = 2# no space is needed
# def x = 3
x + y
#= {result: 3}
```

A comment may hold any text: quotes in a comment open no String, and brackets in it need no match.
A comment on the last line needs no line break after it.

A comment and the line break that ends it read as that line break alone.
So a comment may end any line.
A line holding only a comment reads as a blank line, and may stand anywhere a blank line may:
inside brackets, between `if` branches, between `match` arms, inside parameter lists and patterns,
after `->`, and between continuation lines.

A script may begin with a shebang line, such as `#!/usr/bin/env frost`; it starts with `#`, so it
is an ordinary comment:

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

Because a comment runs to the end of its line, it hides whatever follows it there, including a
closing bracket or a definition's value:

```rejected-frost
print(1 # )
```

This is rejected with "expected `,` or `)`, but found the end of input".

```rejected-frost
def x = # 1
```

This is rejected with "expected an expression, but found a line break".

An [interpolation](frost:lang.types.text) cannot hold a comment, since a `#` there would hide the rest of the line,
including the closing brace and quote.
The error's help says "an interpolation cannot hold a comment":

```rejected-frost
def a = 1
$'value: ${a # the value}'
```

`//` and `/* ... */` are not comments.
They are rejected with the help "a comment starts with `#`".
After an operand, `//` gets help for both of its likely meanings: "Frost has no `//`; `/` on Ints
already gives an Int, rounding toward zero; a comment starts with `#`":

```rejected-frost
// a note
def q = 7 // 2
```

`--` is not a comment either: it is two `-` operators (see [`lang.operators`]).
A line starting with `--` is an expression: `-- a note` is `-(-a)` followed by `note`, which is
rejected with "expected a line break or `;`, but found `note`".
After an operand, `x -- note` is `x - (-note)`: it is rejected only if `note` is not defined, and
otherwise computes a value, with a warning.

## Whitespace

A space, a tab, a form feed, and a carriage return not followed by a line feed are whitespace.
Whitespace separates tokens and is otherwise insignificant: a run of it means the same as one
space, and indentation carries no meaning.

```frost
    def a = 1
def b    =    2
        a + b
#= {result: 3}
```

Indentation makes no block.
Statements indented under a lambda's `->` are not its body: a body with statements goes in braces
(see [`lang.functions`]).
This is rejected with the help "a function body with statements goes in braces: `-> { ... }`":

```rejected-frost
defn f(a) ->
    def y = a
    y
```

Likewise, an `if` branch is one expression, and statements indented under its `:` are not one
branch; several statements go in a `do` block (see [`lang.expressions`]).

A form feed and a lone carriage return are whitespace within a line, not line breaks.
Two statements separated only by one sit on the same line, which is an error
(see Semicolons, below).

Other characters that look like whitespace are errors: a vertical tab (U+000B) gets the help "this
is not a plain space; replace it with one", and non-ASCII spaces and zero-width characters get the
help in the table of lookalike characters above.

### Spaces between tokens

A space is needed only between two words, such as a keyword and a name: `def x` binds `x`, but
`defx` is a single name.
Operators and punctuation separate themselves, so no space is needed around them.
A bracket touching a keyword separates it as a space would:

```frost
def f=fn(x)->x+1
[f(1), true and(false), not(false), (null)or(3), if(true):1 else:2, do{5}]
#= {result: [2, false, true, 3, 1, 5]}
```

A decimal number ends where its digits end, so a keyword may touch it: `1or 2` is `1 or 2`; a
number in another base, such as `0xff`, runs to the end of its word instead
(see [`lang.types.numbers`]).

A space before a call's `(` ([`lang.expressions`]) or an index's `[`
([`lang.types.collections`]), on the same line, still makes a call or an index.
The one exception is `$(`: a `$` touching `(` begins an abbreviated lambda.
So inside an abbreviated lambda, `$ (1)` calls the placeholder `$`, while `$(1)` would begin a
nested abbreviated lambda, which is an error (see [`lang.functions`]).
Spaces around a `.` are allowed:

```frost
def m = {k: 7}
[(fn x -> x + 1) (1), [7, 8] [0], m . k]
#= {result: [2, 7, 7]}
```

Only a line break stops a call or an index (see Line breaks, below).

Operator characters separated by a space are separate tokens: `< =` is `<` followed by `=`, never
`<=`, and `* *` is two `*` (see [`lang.operators`]).

## Line breaks

A line break is a line feed (LF) or a carriage return followed by a line feed (CRLF).
The two are alike everywhere, and one script may mix them.
The last line of a script needs no line break after it.
Blank lines are ignored.
Inside a String, line breaks follow the String's form (see [`lang.types.text`]).

### A line break ends a statement

A line break ends a statement:

```frost
def a = 1
def b = a + 1

[a, b]
#= {result: [1, 2]}
```

Outside brackets, a line break ends the statement wherever it falls, so a line break inside an
unfinished expression or definition is an error.
A line ending in a binary operator, `and`, `or`, a prefix `-` or `not`, or `=` does not continue
onto the next line.
Neither does a line starting with an operator that cannot begin an expression, such as `+`, `==`,
or `or`.
The error's help reads "a line continues only when the next line starts with `.`, `@`, or `->`;
otherwise, wrap the expression in parentheses":

```rejected-frost
def total = 1 +
    2
def ok = total
    == 3
```

Inside parentheses, the same expressions may span lines (see Inside brackets, below):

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

A definition's head stays on one line: a line break directly after `def`, `defn`, `export`, or a
pattern's `as`, between a `def`'s pattern and its `=`, or between a `defn`'s name and its `(`, is
an error.
A `do` block's `{` and a `match`'s `{` stay on the line of what comes before them, unless inside
brackets:

```rejected-frost
def x = do
{
    1
}
```

This is rejected with "expected `{`, but found a line break".
Inside parentheses, the same layout is accepted:

```frost
(do
    { 1 })
#= {result: 1}
```

A line that can begin an expression is a statement of its own, not a continuation of the line
before.
A line starting with `(` does not call the value before it, a line starting with `[` does not
index it, and a line starting with `-` does not subtract from it:

```frost
def f = fn x -> x * 100
def g = f
(5)
def a = 10
def b = a
    - 1
[g(1), b]
#= {result: [100, 10]}
```

Likewise, a line starting with a `.` and a digit, such as `.5`, begins a Float, not a
continuation:

```frost
def a = 1
.5
#= {result: 0.5}
```

Some constructs allow further layouts, each documented with its construct:
an `if` branch may start on the line after its `:`, and `elif` and `else` may start later lines
(see [`lang.expressions`]); a lambda's body may start on the line after its `->`
(see [`lang.functions`]); and a `match` arm's pattern may break lines around `is`, `|`, `as`, and
a guard (see [`lang.patterns`]).

### Inside brackets

Inside brackets, line breaks are insignificant: between list items and their commas, after an
opening bracket and before a closing one, and around operators.
This holds inside `(...)`, `[...]`, and `$(...)`, and inside the braces of a Map literal, a Map
pattern, and a `match`'s arms:

```frost
def xs = [
    1,

    2,
]
def n = len(
    xs
)
def ok = (n > 1
    and
    n < 5)
[xs, n, ok]
#= {result: [[1, 2], 2, true]}
```

A block's braces, those of a `do` block or a lambda's block body, are not brackets in this sense:
inside a block, line breaks end statements again, even when the block itself sits inside brackets.
Parentheses inside the block make them insignificant once more:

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

Without them, `1 +` ending a line in a block is rejected as it would be at the top level:

```rejected-frost
print(do {
    1 +
        2
})
```

Inside brackets, a line starting with `-` continues the expression before it.
In an Array written one element per line, a missing comma before a negative element silently
subtracts:

```frost
def n = 1
[
    n
    -1
]
#= {result: [0]}
```

An unclosed bracket reads the lines after it as more of its contents, so the error lands on a
later line.
Here the second line reads as another argument of the first call:

```rejected-frost
print(len([1])
print(2)
```

This is rejected with "expected `,` or `)`, but found `print`" at the second line, with the open
call labeled "in this call".

A call's `(` and an index's `[` belong on the line of what they apply to.
Inside brackets, a `(` or `[` starting the line after a name is an error, not a call or an index.
In an Array, it reads as the next element, missing its comma:

```rejected-frost
def f = fn x -> x
[f
    (5)]
```

This is rejected with "expected `,` or `]`, but found `(`".

A few parts stay on one line even inside brackets, where a line break between them is an error:

- A `:` stays on the line of what comes before it: an `if` or `elif` condition and its `:`, `else`
  and its `:`, a Map entry's key and its `:`, a Map pattern entry's key and its `:`, and a guard's
  `if` and its `:`. The help reads "a `:` must stay on the line of what comes before it".
- A `.` and the field name after it.
- A lambda's head: `fn` and what follows it, a named lambda's function name and its `(`, and parameters
  written without parentheses, around each comma. A `->` starting the next line still continues
  the head (see Continuation lines, below).
- `...` and the name after it, in a rest parameter or a rest binding.
- A Map pattern's key and the `?` marking it optional.
- A format String and its interpolations, which are single-line.

```rejected-frost
def m = {
    a
        : 1
}
```

This is rejected with "expected `:`, but found a line break".

### Continuation lines

A line starting with `.`, `@`, or `->` continues the line before, as if the two lines were
joined.
None of the three can begin an expression, so the line cannot be a statement of its own:

```frost
def m = {items: [1, 2, 3, 4]}
m
    .items
    @ filter(fn x -> x % 2 == 0)
    @ map(fn x -> x * 10)
#= {result: [20, 40]}
```

```frost
def add = fn x, y
    -> x + y
add(1, 2)
#= {result: 3}
```

Blank lines and comment lines may stand between continued lines.
Indentation does not matter: a continuation line at the left margin still continues:

```frost
def n = [1, 2, 3]
    # keep the odd ones

    @ filter(fn x -> x % 2 == 1)
@ len() # count them
n
#= {result: 2}
```

Because the lines read as joined, a continuation applies to whatever it would apply to on one
line.
That is the operand immediately before it, since `.` and `@` bind tighter than the prefix and
binary operators (see [`lang.operators`]).
After `1 + xs`, a continued `@ len()` threads only `xs`; after an `if`, a continued `.k` applies to
the `else` branch's expression; after a lambda with an expression body, it extends the body; after
a definition, it extends the definition's value:

```frost
def xs = [1, 2, 3]
defn pick(c) -> if c: {k: 1} else: {k: 2}
    .k
[
    1 + xs
        @ len(),
    pick(true),
    pick(false),
]
#= {result: [4, {k: 1}, 2]}
```

A lambda with a block body ends at its `}` (see [`lang.functions`]), so a continuation after it
applies to the lambda, not to the body's value:

```frost
def kind = fn -> { [1, 2] }
    @ type()
kind
#= {result: 'Function'}
```

A `defn` whose body is a block ends there too, and a continuation line after it has nothing to
continue.
It is rejected with "expected an expression, but found `@`", or `.` for a continued `.`:

```rejected-frost
defn pair() -> { [1, 2] }
    @ len()
```

To continue a whole expression, wrap it in parentheses first.

After an `@` and its callee, a continued `.` extends the callee, so the lines `3 @ lib` and
`.double()` read as `3 @ lib.double()`:

```frost
def lib = {double: fn x -> x * 2}
3 @ lib
    .double()
#= {result: 6}
```

A continuation may also extend a `match`'s value or an `if`'s condition, whose `{` or `:` then
follows on the continued line.
A continued chain ends like any statement: another statement on its last line needs a `;`.

Outside brackets, a line ending in `.` or `@` does not continue onto the next: the `.` or `@`
must start the continued line.
A `.` ending a line is an error even inside brackets, with the help "move the `.` to the start of the next line, where
it continues the expression":

```rejected-frost
def m = {k: 1}
def v = m.
    k
```

An `@` may end a line inside brackets, where line breaks are insignificant.

A continuation line needs a line before it to continue.
One at the start of a script or a block, or after a `;`, is an error, as in
"expected an expression, but found `@`".

A backslash at the end of a line does not continue it, as it would in Python or a shell.
It gets the help on continuing lines:

```rejected-frost
def x = 1 + \
    2
```

## Semicolons

A `;` ends a statement, as a line break does, so several statements may share a line:

```frost
def a = 1; def b = 2; a + b
#= {result: 3}
```

Semicolons and line breaks mix freely, in a block as at the top level.
A `;` may come before the first statement, after the last, or after one a line break also ends.
Several may follow one another.
None of these changes anything:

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

Two statements on one line need a `;` between them.
Without one, the error reads "expected a line break or `;`".
Where the second statement is a definition, its help reads "separate statements with a line break
or `;`":

```rejected-frost
def a = 1 def b = 2
print(1)print(2)
```

A `;` separates statements and nothing else.
It is an error inside parentheses, between a call's arguments, Array elements, Map entries, or
`match` arms, inside an arm's result, inside an interpolation, and where a value belongs, as right
after `=`.
Between list items, the help names the `,` instead, as in "separate Array elements with `,`, not
`;`":

```rejected-frost
[1; 2]
```

A `;` ends an `if`, so an `else` after one starts a statement of its own, and no statement can
start with `else`.
This is rejected with "expected an expression, but found `else`":

```rejected-frost
if true: 1; else: 2
```

Semicolons are not statements: a `do` block holding only semicolons is empty, and an error
(see [`lang.expressions`]).

## Commas

A `,` separates the items of a list: Array elements, Map entries, a call's arguments, parameters,
pattern elements and entries, and `match` arms.
A line break does not separate items; they need commas even on separate lines.
The error's help says so, as in "separate Array elements with `,`, even across lines":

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
    [1, 2] @ map(fn n -> n * 2,),
]
#= {result: [3, {a: 1, b: 2}, 'one', [2, 4]]}
```

A trailing comma does not change a function's arity:

```frost
defn one(x,) -> x
one(1, 2)
#= {raises: 'expects 1 argument'}
```

A trailing comma is an error where no item could follow:

- after a rest parameter or a rest binding, which comes last;
- after parameters written without parentheses: the help reads "parameters without parentheses
  take no trailing comma";
- alone, with no item before it: `[,]`, `f(,)`, `fn (,) -> 1`, and `xs @ f(,)`, whose threaded
  value is not written in the list; `{,}` gets the help "an empty Map is written `{}`";
- doubled, as in `[1, 2,,]`, or leading, as in `[, 1]`;
- in an index, an interpolation, or an abbreviated lambda's `$(...)` ([`lang.functions`]), each
  of which holds one expression, not a list;
- in parentheses around an expression: Frost has no tuples, and the help says to use an Array.

```rejected-frost
def f = fn x, -> x
(1,)
```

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

A word starting with a digit is a number, not a name: `1x` is the number `1` touching the name `x`,
which is an error.
A name holds no other characters:

- A `-` between names is subtraction: `my-name` is `my` minus `name`.
- `?` and `!` cannot appear in a name; the help reads "Frost names cannot contain `?` or `!`".
- A name takes no `$` sigil; `$count` gets the help "Frost names have no `$` sigil; write `count`".
- A non-ASCII letter is an error (see Source text, above).

```frost
def my = 5
def name = 2
my-name
#= {result: 3}
```

A name may start with, end with, or contain a keyword: the longest word is read, so `define` is a
name, not `def` followed by `ine`.

```frost
def define = 1
def iffy = 2
def undo = 3
def not_null = 4
[define, iffy, undo, not_null]
#= {result: [1, 2, 3, 4]}
```

How a name is bound, and where it is visible, is on [`lang.bindings`].

### The discard `_`

`_` alone is the discard, not a name.
It cannot be read: `_` as an expression is rejected with "`_` is not defined".
The discard as a parameter is on [`lang.functions`], and in a pattern on [`lang.patterns`].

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

A keyword is never a name.
It cannot:

- be bound by a definition or a pattern;
- name a parameter or a function;
- follow a `.` as a field name;
- stand as a shorthand Map entry, or as a Map entry's key or a Map pattern's key written without
  brackets.

The help reads "`if` is a keyword, so it cannot be a name".
For a key written before a `:` without brackets, in a Map literal or a Map pattern, the error is
"expected a name or `[`", with the help "`if` is a keyword; write the key in brackets:
`["if"]: ...`".
After a `.`, the help reads "`if` is a keyword; index with brackets instead: `x["if"]`".

```rejected-frost
def if = 1
{match: 1}
```

Such a key is written as a computed key, `['if']` (see [`lang.types.collections`] and
[`lang.patterns`]).

Keywords are case-sensitive and lowercase.
`True`, `Null`, and `None` are ordinary names: unless bound, `True` is rejected with "`True` is
not defined".

Another language's binding word, such as `var`, before a keyword gets help on both habits, as in
"Frost has no `var`; bind with `def`, and `if` is a keyword, so it cannot be a name".

### Type names

The type names `Null`, `Bool`, `Int`, `Float`, `String`, `Bytes`, `Array`, `Map`, `Function`,
and `Opaque`, and the type category names `Primitive`, `Numeric`, `Structured`, `Flat`, and
`Nonnull`, are contextual keywords: they have a special meaning only after `is`, in a type
constraint (see [`lang.patterns`]).

Elsewhere they are ordinary names, valid but inadvisable as bindings.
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

Binding a type or category name in any definition position draws the warning "`String` is a
type name, but here it binds a name", whose help shows the type test `_ is String`
(see [`lang.errors`] for warnings).
How a type name must be spelled after `is` is on [`lang.patterns`].

### Words that are ordinary names

Some words that other languages reserve, or that name a statement there, are ordinary names in
Frost.
`map`, `filter`, `reduce`, `each`, `import`, and `imported` are globals
([`global@map`], [`global@filter`], [`global@reduce`], [`global@each`], [`global@import`],
[`global@imported`]): names every script has (see [`lang.overview`]), which a binding may shadow
like any other (see [`lang.bindings`]).
`foreach`, `init`, and `with` are ordinary names with no meaning of their own.

```frost
def with = 1
def foreach = 2
defn twice(map) -> map * 2
[with, foreach, twice(3), map([1], fn x -> x + 1)]
#= {result: [1, 2, 6, [2]]}
```

So are words other languages reserve for statements and values, such as `let`, `var`, `return`,
`for`, `while`, `try`, `throw`, `then`, `end`, `in`, `function`, `self`, and `nil`.
`const` is a global ([`global@const`]).
Where one of these stands as a statement word, as in `let x = 1` or `return x`, the error's help
names Frost's form, as in "Frost has no `let`; bind a name with `def`: `def x = ...`"
(see [`lang.bindings`] and [`lang.functions`]).

```frost
def let = 1
def return = fn x -> x + let
return(1)
#= {result: 2}
```

### String prefixes

`x` and `R` are ordinary names, except where a literal starts with them:
`x` touching a quote begins a Bytes literal, and `R` touching `'(` or `"(` begins a raw String
(see [`lang.types.text`]).
So `x'00ff'` is one Bytes literal, even where a name `x` is bound:

```frost
def x = 'a'
def R = 'b'
[x + R, type(x'00ff'), R'(raw)']
#= {result: ['ab', 'Bytes', 'raw']}
```

### Placeholders

`$`, `$1` to `$9`, and `$$` are placeholders, which exist only inside an abbreviated lambda,
`$(...)` (see [`lang.functions`]).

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

The operators, `.` and `@` among them, are on [`lang.operators`].

## Nesting limits

Source nested too deeply is a compile error.
Brackets nested past the limit are rejected with "nested too deeply", and an operator chain too
long, such as `1 + 1 + 1 + ...` with a thousand links, is rejected with "expression too deep",
though it nests no brackets.
Ordinary code stays far within the limits: brackets nested 50 deep, or a chain of 200
operators, compile as shallower code does.
