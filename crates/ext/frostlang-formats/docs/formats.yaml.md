# ext.formats.yaml

The `ext.formats.yaml` module decodes YAML text into values and encodes values as YAML text.
[YAML](https://yaml.org) is a text format often used for configuration files.
It is part of the [`ext.formats`] extension:

```frost illustrative
def yaml = import('ext.formats.yaml')
def fs = import('std.fs')

fs.read('config.yaml') @ yaml.decode()
```

Each Frost type has a YAML form:

| Frost | YAML |
|---|---|
| Null | `null` |
| Bool | `true` or `false` |
| Int | an integer, such as `3` |
| Float | a float, such as `3.0` |
| [`std.math.SpecialFloat`] | `.inf`, `-.inf`, or `.nan` |
| String | a string |
| Array | a sequence |
| Map | a mapping |

A SpecialFloat is the Opaque that holds NaN or an infinity, which no Float can hold.
Bytes, Functions, and other Opaques have no YAML form.
Map keys may be Bools, Ints, Floats, and Strings.
Arrays and Maps nest at most 64 deep.

## `yaml.decode`

Decodes YAML text into the value it holds.

```frost signature
yaml.decode(text)
```

`text` is a String holding one YAML document.
It may be in block style, where indented lines show the structure,
in flow style, with `[a, b]` for a sequence and `{key: value}` for a mapping,
or in a mix of the two, as here:

```frost
yaml.decode('''
    name: web
    port: 8080
    hosts: [a.example, b.example]
    ''')
#= {result: {name: 'web', port: 8080, hosts: ['a.example', 'b.example']}}
```

Without a tag (below), a quoted value is a String.
An unquoted one is read by its form:

- `null`, `~`, and a missing value, as in `a:`, are Null.
  Empty text, or text holding only comments, is Null too.
- `true` and `false` are Bools.
  Words some YAML readers take for Bools, such as `yes` and `on`, are Strings.
- An integer is an Int.
  It is decimal, or hexadecimal, octal, or binary after `0x`, `0o`, or `0b`.
- A float is a Float.
- `.inf`, `-.inf`, and `.nan` are SpecialFloats.
- Dates and times are Strings.

Here `yes`, the quoted `'42'`, and the date are Strings, `true` is a Bool, `0x1F` is an Int, and the missing value is Null:

```frost
yaml.decode('''
    a: yes
    b: true
    c: 0x1F
    d: '42'
    e:
    f: 2001-12-14
    ''')
#= {result: {a: 'yes', b: true, c: 31, d: '42', e: null, f: '2001-12-14'}}
```

An integer outside the Int range is the nearest Float:

```frost
yaml.decode('[99999999999999999999]')
#= {result: [1e20]}
```

An anchor, `&name`, labels a value, and an alias, `*name`, stands for that value elsewhere:

```frost
yaml.decode('''
    owner: &admin ada
    reviewer: *admin
    ''')
#= {result: {owner: 'ada', reviewer: 'ada'}}
```

A merge key, `<<`, copies the entries of another mapping, usually given by an alias, into the mapping that holds it.
Its value may also be a sequence of mappings, and each is merged.
Where keys clash, the mapping's own entry wins, and an earlier merged mapping wins over a later one:

```frost
def settings = yaml.decode('''
    base: &base {host: localhost, port: 80}
    dev:
      <<: *base
      port: 8080
    ''')

settings.dev
#= {result: {host: 'localhost', port: 8080}}
```

A tag written before a value sets its type: `!!str`, `!!int`, `!!float`, `!!bool`, or `!!null`.
A sequence may carry `!!seq`, and a mapping `!!map`.
`!!binary` takes base64 text and gives the text it encodes, as a String; the decoded octets must be UTF-8.

```frost
yaml.decode('[!!str 1, !!float 2, !!binary aGk=]')
#= {result: ['1', 2.0, 'hi']}
```

A byte order mark at the start of `text` is skipped.

Raises an error if `text` is not a String, is not valid YAML, or holds any of:

- more than one document, as when documents are separated by `---`;
- a tag other than those above, or one that does not fit its value, such as `!!int x`;
- a merge key whose value is not a mapping, a sequence of mappings, or Null (which merges nothing);
- a mapping key that is not a Bool, Int, Float, or String, such as `null` or a sequence;
- the same key twice;
- aliases that expand to a very large value, as text built to exhaust memory does;
- Arrays and Maps nested more than 64 deep.

```frost
yaml.decode('''
    id: 1
    id: 2
    ''')
#= {raises: 'duplicate'}
```

To decode YAML held in Bytes, convert them to a String first with [`global@from_utf8`].

[`yaml.encode`] does the reverse.

## `yaml.encode`

Encodes a value as YAML text.

```frost signature
yaml.encode(value)
```

Returns a String in block style, ending with a line break; an empty Array or Map is written `[]` or `{}`.
Map entries are written in key order ([`lang.types.collections`]), so `hosts` comes first here:

```frost
yaml.encode({name: 'web', port: 8080, hosts: ['a.example', 'b.example']})
#= {result: 'hosts:\n- a.example\n- b.example\nname: web\nport: 8080\n'}
```

A Float is always written with a fraction or an exponent, such as `1.0`, so it decodes as a Float again.
A String is written in double quotes where plain text would read back as something else, such as `true`, `1`, or text with a leading space,
and where other YAML readers may take it for a Bool, such as `yes` or `on`.
A String of several lines is written as a block of lines after `|`,
or in double quotes if it is a Map key or holds a control character other than a tab, such as a carriage return.

```frost
yaml.encode([1.0, 'true', 'yes', 'plain text'])
#= {result: '- 1.0\n- "true"\n- "yes"\n- plain text\n'}
```

Raises an error if `value` holds Bytes (as a value or a Map key), a Function, or an Opaque other than a SpecialFloat,
or nests Arrays and Maps more than 64 deep.

```frost
yaml.encode({id: 7, key: x'00ff'})
#= {raises: 'Bytes'}
```

To put Bytes in YAML, encode them as a String first, for example with [`std.encoding.b64.encode`],
and after decoding, turn the String back into Bytes with [`std.encoding.b64.decode`].

[`yaml.decode`] does the reverse.
