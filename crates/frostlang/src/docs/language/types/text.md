# Text

Frost has two types for text and binary data: a String holds Unicode text, and Bytes hold binary data.
This page covers how to write each, and how the two relate.

## Strings

A String is a sequence of characters.
Each character is a Unicode scalar value: any code point except a surrogate.
Data that is not valid Unicode text belongs in Bytes.

String literals come in four forms, which all make a String:

| Form | Written | Escapes | Interpolation | Lines |
|---|---|---|---|---|
| Quoted String | `'...'` or `"..."` | yes | no | one |
| Raw String | `R'(...)'` or `R"(...)"` | none | no | one |
| Multiline String | `'''...'''` or `"""..."""` | yes, but not `\n` or `\r` | no | several |
| Format String | `$'...'` or `$"..."` | yes, and `\$` | `${...}` | one |

[`lang.operators`] covers joining Strings with `+`, and String equality and ordering.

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

NUL is an ordinary character, so `'a\0b'` has three characters.

## Quoted Strings

A quoted String is written between single quotes or double quotes.
Both quote styles make the same String.
Inside either one, the other quote is ordinary text.
To put the String's own quote inside it, write a backslash before it:

```frost
['it\'s' == "it's", "say \"hi\"" == 'say "hi"']
#= {result: [true, true]}
```

A doubled quote, as in `'it''s'`, is rejected.

Every character is taken as written, except the String's own quote, which ends it, and a backslash, which begins an escape.
A quoted String must end on the line where it starts, even when the line ends with a backslash.
`$` is text, since only a format String interpolates:

```frost
'${name} costs $5'
#= {result: '${name} costs $5'}
```

To write a long String across several lines, join its parts with `+` inside parentheses or other brackets, where line breaks are allowed ([`lang.lexical`]):

```frost
def text = ('first part, '
    + 'second part')

text
#= {result: 'first part, second part'}
```

Two Strings written side by side are rejected, even on separate lines inside brackets:

```rejected-frost
def path = 'usr' '/bin'
```

Join them with `+` instead.

## Escapes

An escape is a backslash followed by one or more characters, and stands for one character.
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

The braces are required, and hold only hex digits.
The value must be a Unicode scalar value: at most `10FFFF`, and not a surrogate (`D800` to `DFFF`).

Any other backslash sequence is rejected, including an escape the table does not give for that form, such as `\"` in a `'...'` String.
`\x` is rejected too:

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

A raw String takes its text exactly as written: a backslash or a `${` is text.
It is written `R'(`, then the text, then `)'`; or `R"(`, the text, and `)"`.
This suits text full of backslashes, such as Windows paths:

```frost
R'(C:\new\temp)' == 'C:\\new\\temp'
#= {result: true}
```

A raw String ends at the first `)` followed by its own quote.
So a single-quoted raw String cannot hold `)'`, and a double-quoted one cannot hold `)"`.
In `R'(a)'b)'`, the String ends after `a`, and the rest is rejected.
Anything else is text, including its own quote, parentheses, and `)"` in `R'(...)'` or `)'` in `R"(...)"`:

```frost
[R'(it's)', R'(f(x))', R"(a)'b)"]
#= {result: ["it's", 'f(x)', "a)'b"]}
```

A raw String may end with a backslash, as in `R'(dir\)'`.

The `R` must be uppercase, and the parentheses are required: `r'(abc)'` and `R'abc'` are rejected.

A raw String must end on the line where it starts.
For multiline text with backslashes, use a multiline String and write each backslash as `\\`.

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

The opening delimiter must end its line: only whitespace may follow it, not even a comment.
The closing delimiter must start its line, after any indentation.
So `'''abc'''` is rejected.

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

For text that ends in a line break, leave an empty line before the closing delimiter.

Code may follow the closing delimiter on its line.
The whole String is then an operand, as here of `+`:

```frost
def shout = '''
    hey
    ''' + '!'

shout
#= {result: 'hey!'}
```

Only the String's own delimiter ends it.
Other quotes are text, even three of the other kind in a row:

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

### Indentation and whitespace

Every line with text must begin with exactly the closing delimiter's indentation, character for character.
A line indented less is rejected, and so is one indented with tabs where the closing delimiter has spaces, or the reverse.
An escape such as `\t` is text, never indentation.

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

A multiline String has no `\n` or `\r` escape: write a real line break instead.
A `\u{...}` escape may still name a line break character:

```frost
def text = '''
    a\u{a}b
    '''

text
#= {result: 'a\nb'}
```

## Format Strings

A format String is a quoted String with a `$` before it, as `$'...'` or `$"..."`.
Its text may hold interpolations.
An interpolation is `${`, an expression, and `}`.
It evaluates the expression and puts the value, rendered as a String, into the text:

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

A brace that is not part of an interpolation is text, and so is a `}` right after an interpolation's closing brace:

```frost
def x = 7

$'{${x}} {}'
#= {result: '{7} {}'}
```

`\{` is rejected.

A `$` or `{` written as an escape is text, and never forms `${` with its neighbor:

```frost
[$'\u{24}{x}', $'$\u{7b}x}']
#= {result: ['${x}', '${x}']}
```

The `$` must come directly before its quote: `$ 'a'` is rejected.
`$R'(...)'` and `$'''` are rejected too; for text of several lines with interpolations, write `\n` in a format String.

### Interpolations

An interpolation holds exactly one expression, of any kind:

```frost
def xs = [1, 2, 3]

[
    $'${len(xs)} items',
    $'total ${xs @ reduce($($1 + $2))}',
    $'that is ${if len(xs) > 2: 'many' else: 'few'}',
]
#= {result: ['3 items', 'total 6', 'that is many']}
```

An empty interpolation is rejected.
For statements, use a `do` expression ([`lang.expressions`]):

```frost
$'${do { def y = 2; y * y }}'
#= {result: '4'}
```

An interpolation must end with `}` on the same line, before its format String's closing quote.
It cannot hold a comment.

Inside an interpolation, a String or Bytes literal is read whole.
Braces and quotes inside it are its text, and never end the interpolation:

```frost
[$'${'}'}', $'${"{"}', $'${R'(\)'}']
#= {result: ['}', '{', '\\']}
```

A Map literal's braces pair up as code, so a Map literal may begin right after `${` and end right before its `}`:

```frost
[$'${{a: 1}.a}', $'${{}}']
#= {result: ['1', '{}']}
```

`${` interpolates only in a format String's text.
To interpolate inside an interpolation, write a nested format String:

```frost
$'<${$'(${1 + 1})'}>'
#= {result: '<(2)>'}
```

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

To format a value, such as a Float to a fixed number of places, call a library function inside the interpolation, such as [`std.encoding.fmt_fixed`] or [`std.string.pad_left`]:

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

### In patterns and abbreviated lambdas

A format String in a pattern is a value to compare against ([`lang.patterns`]).

In an abbreviated lambda, a placeholder inside an interpolation belongs to the lambda, but a `$` in the text stays text ([`lang.functions`]).
Here the `$` after `cost: ` is text, and `${$}` interpolates the lambda's argument:

```frost
[1, 2] @ map($($'cost: $${$}'))
#= {result: ['cost: $1', 'cost: $2']}
```

## Bytes

A Bytes value is a sequence of octets, each from 0 to 255, holding any data, valid UTF-8 or not.
A Bytes literal is a lowercase `x` immediately followed by a quote, then pairs of hex digits, then the same quote: `x'...'` or `x"..."`.
Each pair is one octet, and its digits may be uppercase or lowercase.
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

Anything but pairs of hex digits is rejected, including an odd number of digits and a space or `_` between octets.
A Bytes literal must end on the line where it starts.

`X'00'` and `b'...'` are rejected.
For the UTF-8 encoding of a String, use [`global@to_bytes`]:

```frost
to_bytes('hi') == x'6869'
#= {result: true}
```

## Strings and Bytes

String and Bytes are distinct types ([`lang.types`]): a String never equals Bytes, not even its own UTF-8 encoding.
`+` on a String and Bytes raises an error ([`lang.operators`]).

[`global@from_utf8`] decodes UTF-8 Bytes into a String.
[`std.encoding.from_ints`] and [`std.encoding.to_ints`] convert between Bytes and an Array of Ints.

Library functions that work on both, such as [`global@split`] and [`global@replace`], accept a mix of String and Bytes arguments.
They give Bytes if any argument is Bytes.

Functions about text, such as [`global@to_upper`] and [`global@trim`], take Strings only.

[`global@slice`] takes part of a String or Bytes; indexing either raises an error ([`lang.types.collections`]).

A character is a String of length one.
[`std.string.chars`] splits a String into its characters.
