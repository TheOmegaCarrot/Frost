# Geometry

Shapes and their *measures*. See also [the guide](https://example.com/guide).

## Measuring

### `double`

Twice a number, as [`units.half`] halves one, and unlike [`std.math`].

```frost signature
geometry.double(n)
```

```frost
geometry.double(2)
#= {result: 4}
```

```frost
print('doubling')
geometry.double('two')
#= {printed: ['doubling'], raises: 'Int'}
```

```frost
print('one\ntwo')
geometry.double(3)
#= {printed: ['one\ntwo'], result: 6}
```

```frost
geometry.double(null)
#= {raises: ['double', 'Int']}
```

### `origin`

The origin, a point. Compare `ext.survey.measure`, named but not linked: this extension does not require that one.

: A colon begins this paragraph, as mdbook would read a definition.

It is where [measuring](frost:ext.geometry#measuring) begins.

## `pen` {.type}

A pen, holding [`pen.ink`], whose title is not `{{#title Replaced}}`.

### `pen.ink`

The [`pen`]'s ink, which **matters** to [`double`]. Templates write `{{#include a}}` or `{{#playground b}}`.

```frost signature
pen.ink()
```

```text
{{#include ../../book.toml}}
{{ #title Spaced}}
{{#title
Split}}
```

```frost illustrative
geometry.pen.ink()
```

| Shape | Sides |
| :-- | --: |
| triangle | 3 |
| square | 4 |

- One
- Two, with `code`

```toml
sides = 3
```

#### Ink: `blue`, or *black*?

A section within an entry, its name made from code and emphasis.

#### ?!

A section whose name is empty, which no link names.
