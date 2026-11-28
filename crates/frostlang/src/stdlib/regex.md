# Regex

The `std.regex` module matches, replaces, splits, and scans text by regular expression.

```frost illustrative
def regex = import('std.regex')
```

Every function except [`compile`] takes the text first and the pattern second, so it threads with `@`:

```frost
'hello world' @ regex.contains('o w')
#= {result: true}
```

Every function raises an error if the text, the pattern, or a replacement is not a String.
Bytes are not accepted.
Each function compiles its pattern every time it is called.
To use one pattern many times, compile it once with [`compile`].

## Patterns

A pattern is a String.
A raw String suits a pattern, since it takes backslashes as written ([`lang.types.text`]).
In a quoted String, `\d` is not a valid escape; write `'\\d'` instead.

A raw String's own parentheses belong to the String, not to the pattern.
So `R'(\d+)'` is the pattern `\d+`, which has no group.
To make a group, add parentheses inside: `R'((\d+))'` is the pattern `(\d+)`, whose group 1 is the number.
In a replacement, `$1` inserts group 1 ([`replace`]):

```frost
['a1' @ regex.replace(R'(\d+)', '<$1>'), 'a1' @ regex.replace(R'((\d+))', '<$1>')]
#= {result: ['a<>', 'a<1>']}
```

Most characters in a pattern match themselves.
These characters have a special meaning: `\`, `.`, `*`, `+`, `?`, `(`, `)`, `[`, `]`, `{`, `}`, `|`, `^`, and `$`.
To match one of them, put a backslash before it: `\.` matches a period, and `\\` matches a backslash.
A few more escapes match characters that are hard to write:

| Escape | Matches |
|---|---|
| `\n` | a newline |
| `\r` | a carriage return |
| `\t` | a tab |
| `\x{...}` | the character with that hexadecimal code point, such as `\x{e9}` |

```frost
'a.b' @ regex.replace(R'(\.)', '-')
#= {result: 'a-b'}
```

A class matches any one character from a set:

| Class | Matches |
|---|---|
| `.` | any character except a newline |
| `[abc]` | any one of the characters listed |
| `[a-z]` | any one character in the range |
| `[^abc]` | any one character not listed |
| `\d` | an ASCII digit |
| `\w` | an ASCII letter, an ASCII digit, or `_` |
| `\s` | an ASCII whitespace character |
| `\D`, `\W`, `\S` | any character that `\d`, `\w`, or `\s` does not match |

Brackets may mix single characters, ranges, and the classes `\d`, `\w`, `\s`, and their opposites.
Inside brackets, `.` and most other special characters match themselves.
To match `]`, `\`, `^`, or `-` inside brackets, put a backslash before it.

```frost
['a-1' @ regex.matches(R'([a-z]-\d)'), 'v1.2' @ regex.matches(R'(v[\d.]+)')]
#= {result: [true, true]}
```

An anchor matches a position in the text rather than a character:

| Anchor | Matches at |
|---|---|
| `^` | the start of the text |
| `$` | the end of the text |
| `\A` | the start of the text, even with the `m` flag |
| `\z` | the end of the text, even with the `m` flag |
| `\b` | a word boundary: a position with a `\w` character on one side but not the other |
| `\B` | any position that is not a word boundary |

A repetition applies to the item just before it: a character, a class, or a group.

| Repetition | Matches the item |
|---|---|
| `*` | zero or more times |
| `+` | one or more times |
| `?` | zero times or once |
| `{n}` | exactly `n` times |
| `{n,}` | at least `n` times |
| `{n,m}` | from `n` to `m` times |

```frost
'2024-03-15' @ regex.matches(R'(\d{4}-\d{2}-\d{2})')
#= {result: true}
```

A repetition is greedy: it matches as much as it can while the rest of the pattern still matches.
A `?` after it makes it lazy, so it matches as little as it can: `*?`, `+?`, `??`, `{n,}?`, and `{n,m}?`.

```frost
['<a><b>' @ regex.replace('<.+>', '_'), '<a><b>' @ regex.replace('<.+?>', '_')]
#= {result: ['_', '__']}
```

`|` separates alternatives: `cat|dog` matches `cat` or `dog`.
It applies to as much of the pattern as it can, so to limit alternatives to one part of a pattern, put them in a group: `gr(a|e)y` matches `gray` and `grey`.
Alternatives are tried from left to right, and the first one that leads to a match is used.

A group `(...)` makes its contents one item, and captures the text they match.
Groups are numbered from 1 in the order of their opening parentheses.
A named group, `(?<name>...)` or `(?P<name>...)`, is numbered too.
A group's name may use ASCII letters, ASCII digits, and `_`, and may not start with a digit.
`(?:...)` groups without capturing.

Flags change how a pattern matches:

- `i` ignores case.
- `m` makes `^` and `$` match at the start and end of each line.
- `s` lets `.` match a newline.
- `x` ignores whitespace in the pattern and allows comments from `#` to the end of the line. To match a space, write `\ `.

`(?flags)` sets flags for the rest of the pattern; inside a group, for the rest of that group.
`(?flags:...)` sets them only inside its own parentheses, which group without capturing.
Several flags may be combined, as in `(?im)`, and a `-` turns the flags after it off, as in `(?-i)`.

```frost
['HELLO' @ regex.matches('(?i)hello'), 'Ab' @ regex.matches('(?i:a)b'), 'AB' @ regex.matches('(?i:a)b')]
#= {result: [true, true, false]}
```

`.` matches characters outside ASCII, but `\d`, `\w`, `\s`, `\b`, and case-insensitive matching recognize only ASCII characters:
`\w` matches no letter outside ASCII, and `(?i)` does not make such a letter match its other case.
Here `'\u{e9}'` is the letter e with an acute accent:

```frost
['\u{e9}' @ regex.contains('^.$'), '\u{e9}' @ regex.contains(R'(\w)')]
#= {result: [true, false]}
```

Backreferences, lookahead, lookbehind, and Unicode classes such as `\p{L}` are not supported.
Every function that takes a pattern raises an error if the pattern is not valid:

```frost
'abc' @ regex.contains('(a')
#= {raises: 'invalid pattern'}
```

For more depth on these forms, see the [regex-lite syntax documentation](https://docs.rs/regex-lite/0.1.9/regex_lite/#syntax).

## `matches`

Tests whether a pattern matches the whole of a String.

```frost illustrative
regex.matches(text, pattern)
```

Returns `true` only if the pattern matches all of `text`, from start to end.
To find a match anywhere in `text`, use [`contains`].

```frost
['2024' @ regex.matches(R'(\d{4})'), 'in 2024' @ regex.matches(R'(\d{4})')]
#= {result: [true, false]}
```

Each alternative is tried against the whole text, so `'a|ab'` matches `'ab'` through its second alternative:

```frost
'ab' @ regex.matches('a|ab')
#= {result: true}
```

## `contains`

Tests whether a pattern matches anywhere in a String.

```frost illustrative
regex.contains(text, pattern)
```

```frost
'hello world' @ regex.contains(R'(\bw)')
#= {result: true}
```

To search for fixed text rather than a pattern, use [`global@contains`].

## `replace`

Replaces every match of a pattern in a String.

```frost illustrative
regex.replace(text, pattern, replacement)
```

Matches do not overlap: the search for the next match begins where the last one ends.
Returns `text` unchanged if the pattern does not match.

```frost
'a  b   c' @ regex.replace(R'(\s+)', ' ')
#= {result: 'a b c'}
```

`replacement` is a String that may refer to the match:

| Reference | Inserts |
|---|---|
| `$0` | the whole match |
| `$1`, `$2`, ... | the group of that number |
| `$name` | the named group `name` |
| `${1}`, `${name}` | the same; use braces when an ASCII letter, digit, or `_` comes right after |
| `$$` | a literal `$` |

In the next two examples, the outer parentheses of each pattern belong to the raw String:

```frost
'john smith' @ regex.replace(R'((\w+) (\w+))', '$2 $1')
#= {result: 'smith john'}
```

```frost
'2024-03' @ regex.replace(R'((?<year>\d+)-(?<month>\d+))', '${month}/${year}')
#= {result: '03/2024'}
```

A reference takes in every ASCII letter, digit, and `_` after `$`, so `$1x` names a group `1x`.
Write `${1}x` for group 1 followed by `x`:

```frost
['ab' @ regex.replace('(a)', '$1x'), 'ab' @ regex.replace('(a)', '${1}x')]
#= {result: ['b', 'axb']}
```

A reference to a group that does not exist, or that did not take part in the match, inserts nothing.

To replace only the first match, use [`replace_first`].
To compute each replacement, use [`replace_with`].
To replace fixed text rather than a pattern, use [`global@replace`].

## `replace_first`

Replaces the first match of a pattern in a String.

```frost illustrative
regex.replace_first(text, pattern, replacement)
```

`replacement` refers to the match as in [`replace`].
Returns `text` unchanged if the pattern does not match.

```frost
'a1b2' @ regex.replace_first(R'(\d)', '#')
#= {result: 'a#b2'}
```

## `replace_with`

Replaces every match of a pattern in a String with what a function returns for it.

```frost illustrative
regex.replace_with(text, pattern, function)
```

Calls `function` with the text of each match, in order.
The function's result is converted to a String as [`global@to_string`] does.
Matches do not overlap, as in [`replace`].

```frost
'hello world' @ regex.replace_with(R'(\w+)', to_upper)
#= {result: 'HELLO WORLD'}
```

```frost
'a1b2' @ regex.replace_with(R'(\d)', fn digit -> to_int(digit) * 10)
#= {result: 'a10b20'}
```

`function` receives only the text of the whole match, not its groups.
To use groups, refer to them in the replacement String of [`replace`], or find them with [`scan_matches`].

If `function` raises an error, `replace_with` raises it at once.
Raises an error if `function` is not a Function.

## `split`

Splits a String around each match of a pattern.

```frost illustrative
regex.split(text, pattern)
```

Returns an Array of the pieces of `text` between matches.
The matches themselves are not in the result, even where the pattern has groups.
If the pattern does not match, the Array holds `text` alone.

```frost
'a, b,c' @ regex.split(R'(,\s*)')
#= {result: ['a', 'b', 'c']}
```

Empty pieces are kept: one before a match at the start of `text`, one after a match at the end, and one between two matches that touch.
An empty String gives `['']`, unless the pattern matches the empty String: then that one match leaves an empty piece on each side, `['', '']`.

```frost
'a1b2c3' @ regex.split(R'(\d)')
#= {result: ['a', 'b', 'c', '']}
```

To split at fixed text rather than a pattern, use [`global@split`].

## `scan_matches`

Finds every match of a pattern in a String, with its groups.

```frost illustrative
regex.scan_matches(text, pattern)
```

Matches do not overlap, as in [`replace`].
Returns a Map:

- `found`: `true` if there is at least one match.
- `count`: the number of matches.
- `matches`: an Array with a Map for each match, in order.

If nothing matches, the result is `{found: false, count: 0, matches: []}`.

Each match's Map holds:

- `full`: the text of the whole match.
- `groups`: an Array with a Map for each group, starting with the whole match at index 0. Each group's Map holds:
  - `index`: the group's number.
  - `matched`: whether the group took part in the match.
  - `value`: the text the group matched, or `null` if it took no part.
- `named`: a Map from each named group's name to a Map of its `matched` and `value`.
  A named group is in `groups` as well, under its number.

The pattern `R'(\d+)'` has no group of its own, so each match holds only group 0:

```frost
'a1b22' @ regex.scan_matches(R'(\d+)')
#= {result: {
#=     found: true,
#=     count: 2,
#=     matches: [
#=         {full: '1', groups: [{index: 0, matched: true, value: '1'}], named: {}},
#=         {full: '22', groups: [{index: 0, matched: true, value: '22'}], named: {}},
#=     ],
#= }}
```

A group in an alternative that did not match is marked as not taking part:

```frost
def scanned = 'b' @ regex.scan_matches('(?<letter>a)|(?<other>b)')

scanned.matches[0].named
#= {result: {
#=     letter: {matched: false, value: null},
#=     other: {matched: true, value: 'b'},
#= }}
```

To collect one group from each match, use [`global@map`] over `matches`.
Here the pattern is `\w=(\d+)`, whose group 1 is the number:

```frost
def scanned = 'x=1, y=22' @ regex.scan_matches(R'(\w=(\d+))')

scanned.matches @ map($($.groups[1].value))
#= {result: ['1', '22']}
```

## `compile`

Compiles a pattern once, for use many times.

```frost illustrative
regex.compile(pattern)
```

Returns a `compiled_regex`, a Map holding the module's other functions with this pattern built in.
Each takes the same arguments as the module function with the same name, without the pattern, and returns the same result.
So each takes the text first and threads with `@`.
Raises an error if the pattern is not valid.

```frost
def number = regex.compile(R'(\d+)')

[
    'room 12' @ number.contains(),
    'a1b22c' @ number.replace('#'),
    'a1b22c' @ number.split(),
]
#= {result: [true, 'a#b#c', ['a', 'b', 'c']]}
```

## `compiled_regex` {.type}

A pattern compiled by [`compile`]: a Map of functions that each use that pattern.

### `compiled_regex.matches`

Tests whether the pattern matches the whole of a String, as [`matches`] does.

```frost illustrative
compiled_regex.matches(text)
```

```frost
def year = regex.compile(R'(\d{4})')

['2024' @ year.matches(), 'in 2024' @ year.matches()]
#= {result: [true, false]}
```

### `compiled_regex.contains`

Tests whether the pattern matches anywhere in a String, as [`contains`] does.

```frost illustrative
compiled_regex.contains(text)
```

### `compiled_regex.replace`

Replaces every match of the pattern in a String, as [`replace`] does.

```frost illustrative
compiled_regex.replace(text, replacement)
```

Here the pattern is `(\w+)=(\w+)`, with two groups:

```frost
def pair = regex.compile(R'((\w+)=(\w+))')

'a=1 b=2' @ pair.replace('$2:$1')
#= {result: '1:a 2:b'}
```

### `compiled_regex.replace_first`

Replaces the first match of the pattern in a String, as [`replace_first`] does.

```frost illustrative
compiled_regex.replace_first(text, replacement)
```

### `compiled_regex.replace_with`

Replaces every match of the pattern in a String with what a function returns for it, as [`replace_with`] does.

```frost illustrative
compiled_regex.replace_with(text, function)
```

### `compiled_regex.split`

Splits a String around each match of the pattern, as [`split`] does.

```frost illustrative
compiled_regex.split(text)
```

### `compiled_regex.scan_matches`

Finds every match of the pattern in a String, with its groups, as [`scan_matches`] does.

```frost illustrative
compiled_regex.scan_matches(text)
```
