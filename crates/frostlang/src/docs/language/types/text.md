# Text

Frost has two types for text and binary data: a String holds Unicode text, and Bytes hold binary data.
This page covers how to write each, and how the two relate.

## Strings

A String is a sequence of characters.
Each character is a Unicode scalar value: any code point except a surrogate.
A String always holds valid Unicode text.
Data that is not valid Unicode text belongs in Bytes.

String literals come in four forms:

| Form | Written | Escapes | Interpolation | Lines |
|---|---|---|---|---|
| Quoted String | `'...'` or `"..."` | yes | no | one |
| Raw String | `R'(...)'` or `R"(...)"` | none | no | one |
| Multiline String | `'''...'''` or `"""..."""` | yes, but not `\n` or `\r` | no | several |
| Format String | `$'...'` or `$"..."` | yes, and `\$` | `${...}` | one |

The Escapes section below lists which escapes each form takes.
All four forms make the same kind of String:

```frost
def multiline = '''
    x
    '''

[multiline, R'(x)', $'${1}', 'x'] @ map(type)
#= {result: ['String', 'String', 'String', 'String']}
```

In every form, a `#` in the text is part of the text, not a comment ([`lang.lexical`]).

`+` joins two Strings.
[`lang.operators`] covers String equality and ordering.

### Characters

[`global@len`] counts a String's characters, not the octets of its UTF-8 encoding:

```frost
[len('h\u{e9}llo'), len(to_bytes('h\u{e9}llo'))]
#= {result: [5, 6]}
```

Text is never normalized.
A letter followed by a combining accent is two characters.
It does not equal the single precomposed character, even though both look the same:

```frost
['e\u{301}' == '\u{e9}', len('e\u{301}'), len('\u{e9}')]
#= {result: [false, 2, 1]}
```

NUL is an ordinary character.
It does not end a String:

```frost
[len('a\0b'), 'a\0b' == 'ab']
#= {result: [3, false]}
```

## Quoted Strings

A quoted String is written between single quotes or double quotes.
Both quote styles make the same String.
Inside either one, the other quote is ordinary text and needs no escape.
To put the String's own quote inside it, write a backslash before it:

```frost
['it\'s' == "it's", "say \"hi\"" == 'say "hi"']
#= {result: [true, true]}
```

A doubled quote, as in `'it''s'`, is not an escape, and is rejected.

Every character is taken as written except three.
The String's own quote ends it.
A backslash begins an escape.
A line break is not allowed: a quoted String must end on the line where it starts.
A tab and any non-ASCII character are taken as written.
So is `$`, because a quoted String never interpolates.
Here `name` is not defined, and the text stays as written:

```frost
'${name} costs $5 # each'
#= {result: '${name} costs $5 # each'}
```

A backslash at the end of a line does not continue a String onto the next line.
A backslash before the closing quote escapes it, so to end a String with a backslash, write `\\` or use a raw String.

To write a long String across several lines, join its parts with `+` inside parentheses or other brackets, where line breaks are allowed ([`lang.lexical`]):

```frost
def text = ('first part, '
    + 'second part')

text
#= {result: 'first part, second part'}
```

A multiline String is another way.

Two Strings written side by side do not join, even on separate lines inside brackets.
This is rejected:

```rejected-frost
def path = 'usr' '/bin'
```

Join them with `+` instead ([`lang.operators`]):

```frost
'usr' + '/bin'
#= {result: 'usr/bin'}
```

## Escapes

An escape is a backslash followed by one or more characters, and stands for one character.
Quoted, format, and multiline Strings take escapes; a raw String has none.

```frost
[
    len('a\tb'),
    'back\\slash' == R'(back\slash)',
    '\u{41}\u{42}' == 'AB',
]
#= {result: [3, true, true]}
```

The escapes, and the forms that take each:

| Escape | Character | Quoted String | Format String | Multiline String |
|---|---|---|---|---|
| `\n` | line feed (U+000A) | yes | yes | no |
| `\r` | carriage return (U+000D) | yes | yes | no |
| `\t` | tab (U+0009) | yes | yes | yes |
| `\\` | backslash | yes | yes | yes |
| `\0` | NUL (U+0000) | yes | yes | yes |
| `\'` | `'` | in `'...'` only | in `$'...'` only | yes |
| `\"` | `"` | in `"..."` only | in `$"..."` only | yes |
| `\$` | `$` | no | yes | no |
| `\u{...}` | the Unicode scalar value written in hex | yes | yes | yes |

Escapes are read once, from left to right.
`\\` is one backslash, so `'\\n'` is a backslash followed by an `n`, not a line break:

```frost
[len('\\n'), '\\n' == R'(\n)']
#= {result: [2, true]}
```

`\0` is NUL by itself, not the start of an octal escape.
Digits after it are text:

```frost
[len('\012'), '\012' == '\0' + '12']
#= {result: [3, true]}
```

A Unicode escape is `\u` followed by 1 to 6 hex digits in braces.
The digits may be uppercase or lowercase, but the `u` must be lowercase:

```frost
[
    '\u{41}' == '\u{000041}',
    '\u{3a9}' == '\u{3A9}',
    len('\u{10FFFF}'),
]
#= {result: [true, true, 1]}
```

The braces are required.
They hold only hex digits: no sign, `_`, or space.
The value must be a Unicode scalar value: at most `10FFFF`, and not a surrogate (`D800` to `DFFF`).

Any other backslash sequence is rejected.
Escapes are case-sensitive, so `\N` and `\U` are invalid.
A backslash before a space, a tab, or a non-ASCII character is invalid too.
So is an escape the table does not give for that form, such as `\"` in a `'...'` String, or `\$` outside a format String.
An invalid escape is rejected even in code that never runs.
A backslash outside a String or a comment is rejected too.

There is no `\x` escape:

```rejected-frost
def newline = '\x0a'
```

Write the character as `\u{...}` instead:

```frost
'\u{a}' == '\n'
#= {result: true}
```

For binary data, use a Bytes literal.

## Raw Strings

A raw String takes its text exactly as written.
It is written `R'(`, then the text, then `)'`; or `R"(`, the text, and `)"`.
It has no escapes, so a backslash is text.
It never interpolates, so `${` is text too:

```frost
[len(R'(\n)'), R'(${x} text)']
#= {result: [2, '${x} text']}
```

This suits text full of backslashes, such as Windows paths:

```frost
R'(C:\new\temp)' == 'C:\\new\\temp'
#= {result: true}
```

A raw String ends at the first `)` followed by its own quote.
So a single-quoted raw String cannot hold `)'`, and a double-quoted one cannot hold `)"`.
In `R'(a)'b)'`, the String ends after `a`, and the rest is an error.
Anything else is text, including its own quote, parentheses, and `)"` in `R'(...)'` or `)'` in `R"(...)"`:

```frost
[R'(it's)', R'(f(x))', R"(a)'b)"]
#= {result: ["it's", 'f(x)', "a)'b"]}
```

A raw String may end with a backslash, since a backslash escapes nothing in it:

```frost
R'(parent\child\)' == 'parent\\child\\'
#= {result: true}
```

Only `R'(` or `R"(` begins a raw String: the `R` is uppercase, and the parentheses are required.
Elsewhere, `R` and `r` are ordinary names ([`lang.lexical`]).
So `r'(abc)'` and `R'abc'` are each a name followed by a String, and are rejected.

A raw String must end on the line where it starts.
There is no multiline raw String.
For multiline text, use a multiline String and write each backslash as `\\`.

## Multiline Strings

A multiline String is written between triple quotes, `'''` or `"""`.
Its text is the lines between them.
The closing delimiter's indentation is removed from each line, so the text can be indented to match the code around it:

```frost
def query = '''
    SELECT name
    FROM users
      WHERE active
    '''

query
#= {result: 'SELECT name\nFROM users\n  WHERE active'}
```

### Delimiters

The opening delimiter ends its line.
The closing delimiter starts its line, after any indentation.
Neither the line break after the opening delimiter nor the one before the closing delimiter is part of the text.
So a multiline String with no lines between its delimiters is empty, and one with two empty lines is a single line break:

```frost
def empty = '''
'''

def blank = '''


'''

[empty, blank]
#= {result: ['', '\n']}
```

For text that ends in a line break, leave an empty line before the closing delimiter:

```frost
def text = '''
    a

    '''

text
#= {result: 'a\n'}
```

Code may follow the closing delimiter on its line.
The whole String is then an operand, as here of `+`:

```frost
def shout = '''
    hey
    ''' + '!'

shout
#= {result: 'hey!'}
```

Only whitespace may follow the opening delimiter on its line, and it is ignored.
Anything else there is rejected, even a `#`, which is text there and not a comment.
So `'''abc'''` is not a one-line String; it is rejected.
Text before the closing delimiter on its line is rejected too.

Neither kind of quote needs an escape, not even three of the other kind in a row.
Only the String's own delimiter ends it:

```frost
def text = '''
    say "hi", or even """hi"""
    '''

text
#= {result: 'say "hi", or even """hi"""'}
```

To write the delimiter itself as text, escape any one of its quotes, as `\'''`:

```frost
def text = '''
    it\'''s
    '''

text
#= {result: "it'''s"}
```

An escaped backslash escapes nothing after it.
So `\\'''` is an escaped backslash followed by the closing delimiter.
Text comes before that delimiter on its line, so it is rejected.

### Indentation and whitespace

The whitespace before the closing delimiter is the String's indentation.
It is removed from the start of every line.
Indentation past it is kept.
A closing delimiter at the margin removes none:

```frost
def text = '''
    a
      b
'''

text
#= {result: '    a\n      b'}
```

Every line with text must begin with exactly the closing delimiter's indentation, character for character.
A line indented less is rejected.
Tabs and spaces never stand in for each other.
A line indented with tabs under a closing delimiter indented with spaces, or the reverse, is rejected.
Past the required indentation, extra tabs or spaces are kept.

An escape is text, never indentation, even an escape for a tab or a space.
A line indented with `\t` or `\u{20}` escapes instead of real whitespace is indented too little, and is rejected.

A line of only whitespace is an empty line.
It need not match the indentation, and it becomes an empty line in the text:

```frost
def text = '''
    a

    b
    '''

text
#= {result: 'a\n\nb'}
```

Trailing spaces and tabs are removed from every line.
Escaped whitespace is text, and is kept:

```frost
def text = '''
    padded\u{20}
    tabbed\t
    '''

text
#= {result: 'padded \ntabbed\t'}
```

A CRLF line break in a multiline String becomes a line feed in its text.
A lone carriage return is not a line break ([`lang.lexical`]), so in a String of any form it is text.

### Escapes and text

A multiline String takes the escapes `\t`, `\\`, `\0`, `\'`, `\"`, and `\u{...}`.
It takes both quote escapes, whatever its delimiter.
It has no `\n` or `\r`: write a real line break instead.
A `\u{...}` escape may still name a line break character:

```frost
def text = '''
    a\u{a}b
    '''

text
#= {result: 'a\nb'}
```

A backslash at the end of a line is invalid.

`$` is text, and a multiline String never interpolates.
So `\$` is invalid: `$` needs no backslash.

## Format Strings

A format String is a quoted String with a `$` before it, as `$'...'` or `$"..."`.
Its text may hold interpolations.
An interpolation is `${`, an expression, and `}`.
It evaluates the expression and puts the value, rendered as a String, into the text.
The result is a String:

```frost
def name = 'world'

[$'hello, ${name}', $"1 + 2 = ${1 + 2}"]
#= {result: ['hello, world', '1 + 2 = 3']}
```

### Text and escapes

Only `${` starts an interpolation.
A `$` not followed by `{` is text.
`\$` writes a `$` that never interpolates, so `\${` is text:

```frost
def x = 7

[$'price: $5', $'$${x}', $'\${x}']
#= {result: ['price: $5', '$7', '${x}']}
```

This holds even for `$1`, `$$`, and `$(x)`, which look like the placeholders of an abbreviated lambda ([`lang.functions`]):

```frost
$'$1 $$ $(x)'
#= {result: '$1 $$ $(x)'}
```

A brace that is not part of an interpolation is text, and so is a `}` right after an interpolation's closing brace:

```frost
def x = 7

$'{${x}} {}'
#= {result: '{7} {}'}
```

A format String takes the quoted String's escapes, plus `\$` (see the table under Escapes).
A brace needs no escape, and `\{` is invalid.

Interpolations are found in the text as written, before escapes are read.
A `$` or `{` written as an escape is text, and never forms `${` with its neighbor:

```frost
[$'\u{24}{x}', $'$\u{7b}x}']
#= {result: ['${x}', '${x}']}
```

The `$` must come directly before its quote: `$ 'a'` is not a format String, and is rejected.
A format String must end on the line where it starts.
There is no raw or multiline format String: `$R'(...)'` and `$'''` are rejected.
For text of several lines with interpolations, write `\n` in a format String.
Frost has no other format String syntax, such as backquotes or an `f` prefix.

### Interpolations

An interpolation holds one expression of any kind.
It may be a name, a call, operators, `@` threading ([`lang.expressions`]), `if`, `match`, a `do` expression, a lambda, or a collection literal:

```frost
def xs = [1, 2, 3]

[
    $'${len(xs)} items',
    $'total ${xs @ reduce($($1 + $2))}',
    $'that is ${if len(xs) > 2: 'many' else: 'few'}',
]
#= {result: ['3 items', 'total 6', 'that is many']}
```

For statements, use a `do` expression ([`lang.expressions`]):

```frost
$'${do { def y = 2; y * y }}'
#= {result: '4'}
```

An interpolation holds exactly one expression.
An empty interpolation, even one of only whitespace, is rejected, and so are two expressions, a `;`, or a definition.

An interpolation must end with `}` on the same line, before its format String's closing quote.
It cannot hold a comment ([`lang.lexical`]).

Inside an interpolation, a String or Bytes literal is read whole.
This holds for a quoted String of either quote, a raw String, a Bytes literal, and a nested format String.
Braces and quotes inside such a literal are its text.
They never end the interpolation or need a matching brace:

```frost
[$'${'}'}', $'${"{"}', $'${R'(\)'}']
#= {result: ['}', '{', '\\']}
```

A Map literal's braces pair up as code, so a Map literal may begin right after `${` and end right before its `}`:

```frost
[$'${{a: 1}.a}', $'${{}}']
#= {result: ['1', '{}']}
```

A multiline String spans lines, so it cannot appear in an interpolation.

`${` interpolates only in a format String's text.
To interpolate inside an interpolation, write a nested format String:

```frost
$'<${$'(${1 + 1})'}>'
#= {result: '<(2)>'}
```

`${` written directly in an interpolation's code, as in `$'${ ${x} }'`, is rejected.
So is `${...}` in code outside any String.

### Rendering

Each value is rendered as [`global@to_string`] renders it ([`lang.types`]):

```frost
def s = 'say "hi"'

[
    $'${s}',
    $'${null}',
    $'${true} ${1.5} ${x'00ff'}',
    $'${[1, 'a']}',
]
#= {result: ['say "hi"', 'null', "true 1.5 x'00ff'", '[ 1, "a" ]']}
```

A format String never gives Null: `$'${null}'` is the String `'null'`.
Like every String, a format String is truthy, even when empty ([`lang.expressions`]).

A rendered value is never interpolated again, even when it supplies a `$` before a `{`:

```frost
def dollar = '$'

$'${dollar}{x}'
#= {result: '${x}'}
```

An interpolation has no format specifier, such as the `:.2f` in other languages.
To format a value, call a library function inside the interpolation, such as [`std.encoding.fmt_fixed`] or [`std.string.pad_left`]:

```frost
def enc = import('std.encoding')

$'pi is ${3.14159 @ enc.fmt_fixed(2)}'
#= {result: 'pi is 3.14'}
```

### Evaluation

A format String evaluates its interpolations from left to right, each once:

```frost
$'${print('a')} ${print('b')}'
#= {result: 'null null', printed: ['a', 'b']}
```

It evaluates them again every time the format String itself is evaluated:

```frost
defn wrap(v) -> $'<${v}>'

[wrap(1), wrap(2)]
#= {result: ['<1>', '<2>']}
```

If an interpolation raises an error, the format String raises it, and the interpolations after it do not run:

```frost
$'${print('before')}${1 / 0}${print('after')}'
#= {raises: 'by zero', printed: ['before']}
```

### In patterns and abbreviated lambdas

A format String in a pattern is a value to compare against.
The pattern evaluates it, and matches a value equal to the result ([`lang.patterns`]).

In an abbreviated lambda, a placeholder inside an interpolation belongs to the lambda, but a `$` in the text stays text ([`lang.functions`]).
Here the `$` after `cost: ` is text, and `${$}` interpolates the lambda's argument:

```frost
[1, 2] @ map($($'cost: $${$}'))
#= {result: ['cost: $1', 'cost: $2']}
```

## Bytes

A Bytes value is a sequence of octets (bytes), each from 0 to 255.
It may hold any data, valid UTF-8 or not.
A Bytes literal is a lowercase `x` immediately followed by a quote, then pairs of hex digits, then the same quote: `x'...'` or `x"..."`.
Each pair is one octet, and its digits may be uppercase or lowercase.
`x''` is empty Bytes.
[`global@len`] counts octets:

```frost
[
    x'6869' == x"6869",
    x'DEADbeef' == x'deadbeef',
    len(x'00ff80'),
    len(x''),
]
#= {result: [true, true, 3, 0]}
```

`x` begins a Bytes literal only when a quote follows it directly; elsewhere it is an ordinary name ([`lang.lexical`]).

A Bytes literal holds pairs of hex digits and nothing else.
An odd number of digits is rejected.
So is any character that is not a hex digit, such as a letter past `f`, a backslash, a space, tab, or `_` between octets, a non-ASCII character, or the other quote.
A Bytes literal must end on the line where it starts.

Only a lowercase `x` begins a Bytes literal: `X'00'` is rejected, and there is no `b'...'` form.
For the UTF-8 encoding of a String, use [`global@to_bytes`]:

```frost
to_bytes('hi') == x'6869'
#= {result: true}
```

## Strings and Bytes

String and Bytes are distinct types ([`lang.types`]).
A String never equals Bytes ([`lang.operators`]), and the two are distinct Map keys ([`lang.types.collections`]).
`+` joins two Strings or two Bytes, never one of each ([`lang.operators`]).

Field access reads only a String key ([`lang.expressions`]).
Here the key is Bytes, so `m.a` finds nothing:

```frost
def m = {[to_bytes('a')]: 1}

m.a
#= {raises: 'no value'}
```

[`global@to_bytes`] and [`global@from_utf8`] convert between a String and its UTF-8 Bytes ([`lang.types`]).
[`std.encoding.from_ints`] and [`std.encoding.to_ints`] convert between Bytes and an Array of Ints.

Library functions that work on both, such as [`global@split`] and [`global@replace`], accept a mix of String and Bytes arguments.
They give Bytes if any argument is Bytes.

Functions about text, such as [`global@to_upper`] and [`global@trim`], take Strings only.

Strings and Bytes cannot be indexed ([`lang.types.collections`]); [`global@slice`] takes part of one.

There is no character type: a character is a String of length one.
[`std.string.chars`] splits a String into its characters, each a String.
