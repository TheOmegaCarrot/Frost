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

Referenced by: [`game`](../host/game.md), [`ext.geometry.units`](geometry/units.md), [`ext.survey.land.plots`](survey/land/plots.md), [`ext.geometry.pen.ink`](#item.pen.ink), [`ext.survey.measure`](survey.md#item.measure)

### `origin` {#item.origin}

The origin, a point. Compare `ext.survey.measure`, named but not linked: this extension does not require that one.

\: A colon begins this paragraph, as mdbook would read a definition.

It is where [measuring](#section.measuring) begins.

## Type `pen` {#type.pen}

A pen, holding [`pen.ink`](#item.pen.ink), whose title is not `{{#title Replaced}}`.

Referenced by: [`ext.geometry.pen.ink`](#item.pen.ink)

### `pen.ink` {#item.pen.ink}

The [`pen`](#type.pen)'s ink, which **matters** to [`double`](#item.double). Templates write `{{#include a}}` or `{{#playground b}}`.

```
pen.ink()
```

```text
{{#include ../../book.toml}}
{{ #title Spaced}}
{{#title
Split}}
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

Referenced by: [`ext.geometry.pen`](#type.pen)

#### Ink: `blue`, or *black*? {#section.ink-blue-or-black}

A section within an entry, its name made from code and emphasis.

#### ?\!

A section whose name is empty, which no link names.

## Referenced by

[`game`](../host/game.md), [`ext.geometry.units`](geometry/units.md), [`ext.geometry.origin`](#item.origin)
