# Geometry

Shapes and their *measures*, with **care**.

Prose before any entry, with a [link](https://example.com/geometry), a [Frost link](frost:std.math.pi), a shortcut to [`full_turn`], and an autolink: [https://example.com/autolink](https://example.com/autolink).

Text that looks like syntax: 2 \* 3, a \_name\_, \[brackets\], a literal \&amp;, a \#hash, and a \`tick\`.

1\. is not a list marker here.

## Constants

### `full_turn`

The degrees in a full turn.

```frost
360 / 4
#= {result: 90}
```

### `limits.max`

The largest measure, nested in the `limits` Map by path.

```frost
1 / 0
#= {raises: "division by zero"}
```

```frost
print('hi')
#= {result: null, printed: [ "hi" ]}
```

```frost
[1, 2.5, 'x', true, null]
#= {result: [ 1, 2.5, "x", true, null, x'6869', { [1]: "one", ["name"]: "two" } ]}
```

## `shape` {.type}

A shape, as `shape.circle` returns one.

### Using shapes

#### `shape.area`

The shape's area.

```frost signature
shape.area()
```

```frost illustrative
shape.area()
```

#### `shape.scale`

The shape, scaled.

```frost signature
shape.scale(factor)
shape.scale(x, y)
```

##### Details

Scaling by a negative factor mirrors the shape.

## `circle`

A circle of a radius.

```frost signature
geometry.circle(radius, ...options)
```

- A list item.
- An item with `code` and *emphasis*.

  - A nested item.
- An item with two paragraphs.

  Its second paragraph.

* A second list, its marker changed.

1. A numbered item.
2. Another, with a code block:

   ```rust
   let r = 1.0;
   ```

| Name | Sides | Note |
| :-- | :-: | --: |
| triangle | 3 | the `a \| b` case |
| square | 4 | **strong** |
| circle |  | none |

```
A fence naming no language.
```

```toml
radius = 1
```
