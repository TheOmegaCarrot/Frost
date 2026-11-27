# Text

Frost has two types for text and binary data: a String holds Unicode text, and Bytes hold raw bytes.
A String literal takes one of four forms (quoted, raw, multiline, and format), which differ only in how the text is written.

## Strings

A String is a sequence of characters, each a Unicode scalar value: any code point but a surrogate.
A String always holds valid Unicode text; arbitrary bytes are Bytes.

[`global@len`] counts a String's characters, not the bytes of its encoding:

```frost
[len('h\u{e9}llo'), len(to_bytes('h\u{e9}llo'))]
#= {result: [5, 6]}
```

Text is never normalized.
A letter followed by a combining accent is two characters.
It does not equal the single precomposed character, though both display alike:

```frost
['e\u{301}' == '\u{e9}', len('e\u{301}'), len('\u{e9}')]
#= {result: [false, 2, 1]}
```

NUL is an ordinary character; it does not end a String:

```frost
[len('a\0b'), 'a\0b' == 'ab']
#= {result: [3, false]}
```

`+` joins two Strings.
[`lang.operators`] covers String equality and ordering.

The four forms of String literal:

| Form | Written | Escapes | Interpolation | Lines |
|---|---|---|---|---|
| Quoted String | `'...'` or `"..."` | all but `\$` | no | one |
| Raw String | `R'(...)'` or `R"(...)"` | none | no | one |
| Multiline String | `'''...'''` or `"""..."""` | a restricted set | no | several |
| Format String | `$'...'` or `$"..."` | all | `${...}` | one |

Whatever its form, a literal is a String like any other:

```frost
def multiline = '''
    one line
    '''
[multiline == 'one line', R'(a\b)' == 'a\\b', $'${1 + 1}' == '2', type(R'(x)')]
#= {result: [true, true, true, 'String']}
```

In every form, a `#` in the text is text, not a comment ([`lang.lexical`]).

## Quoted Strings

A quoted String is written between single quotes or double quotes.
The two quote styles denote the same String.
Inside either, the other quote is ordinary text and needs no escape:

```frost
['it\'s' == "it's", "say \"hi\"" == 'say "hi"']
#= {result: [true, true]}
```

Every character but the String's own quote, a backslash, and a line break is text, including a tab and any non-ASCII character.
`$` is text: a quoted String never interpolates.
Here `name` is not defined:

```frost
def text = '${name} costs $5 # each'
len(text)
#= {result: 23}
```

A quoted String is single-line.
A String left unclosed on its line is the compile error `unclosed String`, reported at its opening quote:

```rejected-frost
def greeting = 'hello
world'
```

A backslash does not continue a String onto the next line.
A backslash immediately before the closing quote escapes that quote, so the String does not end there.
A String ending in a backslash writes it as `\\`, or is a raw String.

A long String is written across lines as Strings joined with `+` inside parentheses, where line breaks are insignificant ([`lang.lexical`]), or as a multiline String:

```frost
def text = ('first part, '
    + 'second part')
text
#= {result: 'first part, second part'}
```

Two Strings side by side are a compile error, even on separate lines inside brackets, with the help "adjacent Strings do not join; join them with `+`" ([`lang.operators`]):

```rejected-frost
def path = 'usr' '/bin'
```

```frost
'usr' + '/bin'
#= {result: 'usr/bin'}
```

## Escapes

A backslash in a quoted, format, or multiline String begins an escape, which stands for one character:

```frost
[len('a\tb'), 'back\\slash' == R'(back\slash)', '\u{41}\u{42}' == 'AB']
#= {result: [3, true, true]}
```

A raw String has no escapes.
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

Escapes decode once, left to right.
`\\` is one backslash, so `'\\n'` is a backslash then an `n`, not a line break:

```frost
[len('\\n'), '\\n' == R'(\n)']
#= {result: [2, true]}
```

`\0` is NUL alone, not the start of an octal escape.
Digits after it are text:

```frost
[len('\012'), '\012' == '\0' + '12']
#= {result: [3, true]}
```

A Unicode escape is `\u` followed by 1 to 6 hex digits in braces.
The digits take either case; the `u` must be lowercase:

```frost
['\u{41}' == '\u{000041}', '\u{3a9}' == '\u{3A9}', len('\u{10FFFF}')]
#= {result: [true, true, 1]}
```

The braces are required, and hold only hex digits: no sign, `_`, or space.
A malformed Unicode escape is a compile error, with the help "a Unicode escape holds 1 to 6 hex digits in braces, like `\u{e9}`".

The value must be a Unicode scalar value: at most `10FFFF`, and not a surrogate (`D800` to `DFFF`).
Any other value is the compile error "`\u{d800}` is not a valid Unicode scalar value".

Any other backslash sequence is the compile error `invalid escape sequence`, whose help lists the escapes that kind of String takes.
Escapes are case-sensitive, so `\N` and `\U` are invalid.
So are `\x`, `\{`, a backslash before a space, a tab, or a non-ASCII character, and `\$` outside a format String.
Where the character after the backslash is whitespace or a control character, the message names its code point: "invalid escape sequence: `\` followed by U+0020".
Otherwise it shows the escape as written, as "invalid escape sequence `\q`".
In a quoted or format String, a quote escape is valid only for the String's own quote.
`\"` in a `'...'` String is invalid, with the help "`"` needs no backslash in a `'` String".
An invalid escape is rejected even in code that never runs.

There is no `\x` escape for a byte; write the character as `\u{...}`, or use a Bytes literal for raw bytes:

```rejected-frost
def newline = '\x0a'
```

```frost
'\u{a}' == '\n'
#= {result: true}
```

## Raw Strings

A raw String is written `R'(`, its text, and `)'`; or `R"(`, its text, and `)"`.
Its text is taken exactly as written.
It has no escapes, so a backslash is text.
It never interpolates:

```frost
[R'(C:\new\temp)' == 'C:\\new\\temp', len(R'(\n)'), R'(${x} text)']
#= {result: [true, 2, '${x} text']}
```

A raw String ends at the first `)` followed by its own quote.
Before that, it may hold its own quote, parentheses, and the other quote style's closer:

```frost
[R'(it's)', R'(f(x))', R"(a)'b)"]
#= {result: ["it's", 'f(x)', "a)'b"]}
```

A single-quoted raw String cannot hold `)'`, nor a double-quoted one `)"`.
In `R'(a)'b)'`, the String ends after `a`, and the rest is a compile error.

A raw String may end with a backslash, since a backslash escapes nothing in it:

```frost
R'(parent\child\)' == 'parent\\child\\'
#= {result: true}
```

Only an uppercase `R` begins a raw String, and the parentheses are required.
`r'(abc)'` and `R'abc'` are compile errors, with the help "a raw String is written `R'(...)'`".
`R` and `r` are ordinary names when no quote touches them ([`lang.lexical`]).

A raw String is single-line.
One not closed on its line is the compile error `unclosed raw String`.
There is no multiline raw String.
A multiline String takes backslashes as escapes, so it writes a backslash as `\\`.

## Multiline Strings

A multiline String is written between triple quotes, `'''` or `"""`.
Its text is the lines between them, with the closing delimiter's indentation removed from each line:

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

The opening delimiter ends its line: only whitespace may follow it there, and that whitespace is ignored.
Anything else after it is the compile error "multiline String must begin with a newline after the opening delimiter".
That includes a `#`, which is text there, not a comment.
So `'''abc'''` is not a one-line String; it is that error.

The closing delimiter begins its line, after only whitespace.
A closing delimiter after text on its line is the compile error "closing delimiter of multiline String must be on its own line".
Code may follow the closing delimiter on its line, and applies to the whole String:

```frost
def shout = '''
    hey
    ''' + '!'
shout
#= {result: 'hey!'}
```

Neither the line break after the opening delimiter nor the one before the closing delimiter is part of the text.
A multiline String with no lines between its delimiters is empty.
One with two empty lines is a single line break:

```frost
def empty = '''
'''
def blank = '''


'''
[empty, blank]
#= {result: ['', '\n']}
```

So text that ends in a line break has an empty line before the closing delimiter:

```frost
def text = '''
    a

    '''
text
#= {result: 'a\n'}
```

Quotes in the text need no escape, of either kind, even three of the other kind in a row.
Only the String's own delimiter ends it.
To write the delimiter itself as text, escape any one of its quotes, as `\'''`:

```frost
def text = '''
    say "hi", it's """fine"""
    it\'''s
    '''
text
#= {result: 'say "hi", it\'s """fine"""\nit\'\'\'s'}
```

An escaped backslash escapes nothing after it: in `\\'''`, the delimiter is not escaped, so it is a closing delimiter after text on its line: a compile error.
A multiline String left unclosed is the compile error `unclosed multiline String`.

### Indentation and whitespace

The whitespace before the closing delimiter is the String's indentation, and is removed from the start of every line.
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

Every line holding text must begin with exactly the closing delimiter's indentation, character for character.
A line indented less is the compile error "multiline String content is indented less than the closing delimiter".
Tabs and spaces never stand in for each other: a line indented with tabs under a delimiter indented with spaces, or the reverse, is the compile error "multiline String content is indented with different whitespace than the closing delimiter".
Past the required indentation, extra indentation of either kind is kept.

An escape is text, never indentation, even an escape for a tab or a space: a line whose indentation is made up by `\t` or `\u{20}` is indented less.

A line of only whitespace is an empty line, however long.
Empty lines are kept:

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

A CRLF line break in a multiline String is a line feed in its text.
A lone carriage return is not a line break ([`lang.lexical`]), so in a String of any form it is text.

### Escapes and text

A multiline String takes the escapes `\t`, `\\`, `\0`, `\'`, `\"`, and `\u{...}`.
It takes both quote escapes, whatever its delimiter.
It takes real line breaks instead of `\n` and `\r`; a `\u{...}` escape may still name a line break character:

```frost
def text = '''
    a\u{a}b
    '''
text
#= {result: 'a\nb'}
```

A backslash at the end of a line is the compile error "invalid escape sequence: `\` at the end of a line".

`$` is text, and a multiline String never interpolates.
`\$` is invalid: `$` needs no backslash.

## Format Strings

A format String is a quoted String prefixed with `$`, as `$'...'` or `$"..."`, whose text may hold interpolations.
An interpolation, `${` then an expression then `}`, evaluates the expression and puts its value, rendered as a String, into the text.
The result is a String:

```frost
def name = 'world'
[$'hello, ${name}', $"1 + 2 = ${1 + 2}"]
#= {result: ['hello, world', '1 + 2 = 3']}
```

### Text and escapes

The `$` must touch its quote: `$ 'a'` is not a format String, and is rejected.
A format String is single-line, like a quoted String.
One not closed on its line is the compile error `unclosed format String`.
There is no raw or multiline format String: `$R'(...)'` and `$'''` are rejected, the latter with the help "Frost has no multiline format String".

Only `${` interpolates.
A `$` not followed by `{` is text.
`\$` writes a `$` that never interpolates, so `\${` is text:

```frost
def x = 7
[$'price: $5', $'$${x}', $'\${x}', $'$(x) $1 $$']
#= {result: ['price: $5', '$7', '${x}', '$(x) $1 $$']}
```

A brace not part of an interpolation is text, and so is a `}` after one:

```frost
def x = 7
$'{${x}} {}'
#= {result: '{7} {}'}
```

A format String takes the quoted String's escapes and `\$`, as the escape table above shows.
`\{` is not an escape: a brace needs none.

Interpolations are found in the source as written, before escapes decode.
A `$` or `{` written as an escape is text, and never forms `${` with its neighbor:

```frost
[$'\u{24}{x}', $'$\u{7b}x}']
#= {result: ['${x}', '${x}']}
```

### Interpolations

An interpolation holds an expression of any kind: a name, a call, operators, threading, `if`, `match`, a `do` expression, a lambda, a collection literal:

```frost
def xs = [1, 2, 3]
$'${len(xs)} items, total ${xs @ reduce(fn a, b -> a + b)}, ${if len(xs) > 2: 'many' else: 'few'}'
#= {result: '3 items, total 6, many'}
```

It holds exactly one expression.
An empty or whitespace-only interpolation, two expressions, a `;`, and a definition are compile errors.
For statements, use a `do` expression ([`lang.expressions`]):

```frost
$'${do { def y = 2; y * y }}'
#= {result: '4'}
```

An interpolation must be closed.
It holds no line break: it ends with `}` on the same line, as its format String does.
An interpolation with no `}` before its format String's closing quote, as in `$'${1'`, is the compile error "unclosed interpolation in format String".
Its help reads "inside `${...}`, each `{` needs a `}`, and a `'` starts a nested String", naming the format String's own quote.
An interpolation holds no comment ([`lang.lexical`]).

Inside an interpolation, a String or Bytes literal is read whole: a quoted String of either quote, a raw String, a Bytes literal, or a nested format String.
Braces and quotes inside those are their text, and neither end the interpolation nor keep it open.
A Map literal's braces pair up as code, so a Map literal may begin right after `${` or end right before its `}`:

```frost
[$'${'}'}${"{"}', $'<${$'(${1 + 1})'}>', $'${{a: 1}.a}', $'${R'(\)'}']
#= {result: ['}{', '<(2)>', '1', '\\']}
```

A multiline String spans lines, so it cannot appear in an interpolation.
`${` written directly in an interpolation's code, outside a nested format String, is a compile error, with the help "`${` interpolates only in a format String's text, not inside another `${...}`".

A compile error inside an interpolation is reported at its place in the format String.
A malformed expression there also labels its `${` "in this interpolation".

### Rendering

Each value is rendered as [`global@to_string`] renders it ([`lang.types`]):

```frost
def s = 'say "hi"'
[$'${s}', $'${null}', $'${true} ${1.5} ${x'00ff'}', $'${[1, 'a']}']
#= {result: ['say "hi"', 'null', "true 1.5 x'00ff'", '[ 1, "a" ]']}
```

A format String's value is never Null: `$'${null}'` is the String `'null'`.
Even an empty format String is truthy ([`lang.expressions`]).

A rendered value is never re-interpolated, even when it supplies a `$` before a `{`:

```frost
def dollar = '$'
$'${dollar}{x}'
#= {result: '${x}'}
```

### Evaluation

A format String evaluates its interpolations left to right, each once:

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

An interpolation that raises an error raises it from the format String, and the interpolations after it never run:

```frost
$'${print('before')}${1 / 0}${print('after')}'
#= {raises: 'division by zero', printed: ['before']}
```

### In patterns and abbreviated lambdas

A format String in a pattern is a value: it is evaluated, and the value matches when it equals the result ([`lang.patterns`]).

In an abbreviated lambda, a placeholder inside an interpolation is the lambda's, while a `$` in the text stays text ([`lang.functions`]).

## Bytes

A Bytes value is a sequence of bytes, each 0 to 255, valid UTF-8 or not.
A Bytes literal is a lowercase `x` touching a quote, then pairs of hex digits, then the same quote: `x'...'` or `x"..."`.
Each pair is one byte, and its digits take either case.
`x''` is empty Bytes.
[`global@len`] counts bytes:

```frost
[x'6869' == x"6869", x'DEADbeef' == x'deadbeef', len(x'00ff80'), len(x'')]
#= {result: [true, true, 3, 0]}
```

`x` begins a Bytes literal only when it touches a quote; elsewhere it is an ordinary name ([`lang.lexical`]).

A Bytes literal holds hex digits and nothing else.
These are compile errors:

- an odd number of digits: "odd number of hex digits in Bytes literal";
- anything that is not a hex digit, such as text (`x'hello'`), a backslash escape, a `_` between bytes, non-ASCII, or the other quote style: "invalid character `h` in Bytes literal";
- a space or tab between bytes, with the help "a Bytes literal holds pairs of hex digits with no spaces";
- an uppercase `X`, as in `X'00'`, with the help "a Bytes literal is written in hex";
- a literal not closed on its line: "unclosed Bytes literal".

## Strings and Bytes

String and Bytes are distinct types ([`lang.types`]): a String never equals Bytes ([`lang.operators`]), and the two are distinct Map keys ([`lang.types.collections`]).
`+` joins two Strings or two Bytes, never one of each ([`lang.operators`]).

Field access reads only a String key ([`lang.expressions`]):

```frost
def m = {[x'61']: 1}
m.a
#= {raises: 'no value at key'}
```

[`global@to_bytes`] and [`global@from_utf8`] convert between a String and its UTF-8 Bytes ([`lang.types`]).
[`std.encoding.from_ints`] and [`std.encoding.to_ints`] convert between Bytes and an Array of Ints.

Library functions that work on both, such as [`global@split`] and [`global@replace`], accept a mix of String and Bytes arguments, and give Bytes if any argument is Bytes.

Functions about text, such as [`global@to_upper`] and [`global@trim`], take Strings only.

Strings and Bytes cannot be indexed ([`lang.types.collections`]); [`global@slice`] takes part of one.

There is no character type: a character is a String of length one.
[`std.string.chars`] splits a String into its characters, each a String.

## Habits from other languages

Frost rejects these forms from other languages, most with a help line naming the Frost form:

| Elsewhere | In Frost |
|---|---|
| `'it''s'`, a doubled quote | `'it\'s'` or `"it's"` |
| `'a' 'b'`, adjacent Strings | `'a' + 'b'` |
| `` `hi ${x}` ``, `f'hi {x}'`, `F'hi'` | `$'hi ${x}'` |
| `${x}` outside a String | `$'${x}'` |
| `r'C:\dir'` | `R'(C:\dir)'` |
| `R"""(...)"""`, a multiline raw String | a multiline String, `"""..."""` |
| `$'''...'''`, a multiline format String | a format String on one line, with `\n` |
| `b'abc'`, `B'68'`, `X'00ff'` | `x'616263'`, or `to_bytes('abc')` |
| `u'abc'` | `'abc'` |
| `'\x41'` | `'\u{41}'`, or a Bytes literal |
| `\{` in a format String | `{`: a brace needs no escape |
| `$'${x:.2f}'`, formatting inside an interpolation | a library function, such as [`std.encoding.fmt_fixed`] or [`std.string.pad_left`] |
| `\n` outside a String | a backslash escape works only inside a String |
