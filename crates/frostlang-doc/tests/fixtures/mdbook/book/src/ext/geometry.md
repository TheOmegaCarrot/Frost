# Geometry

Shapes and their *measures*. See also [the guide](https://example.com/guide).

## Measuring {#section.measuring}

### `double` {#item.double}

Twice a number, as [`units.half`](geometry/units.md#item.units.half) halves one, and unlike `std.math`.

```
geometry.double(n)
```

```frost
geometry.double(2)
# => 4
```

```frost
print('doubling')
geometry.double('two')
# prints: doubling
# => error mentioning "Int"
```

```frost
print('one\ntwo')
geometry.double(3)
# prints: "one\ntwo"
# => 6
```

```frost
geometry.double(null)
# => error mentioning "double", "Int"
```

### `origin` {#item.origin}

The origin, a point. Compare `ext.survey.measure`, named but not linked: this extension does not require that one.

\: A colon begins this paragraph, as mdbook would read a definition.

It is where [measuring](#section.measuring) begins.

## Type `pen` {#type.pen}

A pen, whose title is not `\{{#title Replaced}}`.

### `pen.ink` {#item.pen.ink}

The pen's ink, which **matters** to [`double`](#item.double). Templates write `\{{#include a}}` or `{{#playground b}}`.

```
pen.ink()
```

```text
\{{#include ../../book.toml}}
```

```frost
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

#### Ink: `blue`, or *black*? {#section.ink-blue-or-black}

A section within an entry, its name made from code and emphasis.

#### ?\!

A section whose name is empty, which no link names.
