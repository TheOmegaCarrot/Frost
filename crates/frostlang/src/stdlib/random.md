# Random

The `std.random` module draws pseudo-random values:
Ints and Floats in a range, Bools, elements chosen from an Array, samples, and shuffled Arrays.
It is for simulations, games, sampling, and tests.

```frost illustrative
def random = import('std.random')
```

Every draw comes from an engine.
The module holds one ready to use, `random.rng`, and [`seed`] makes others whose draws are reproducible:

```frost illustrative
random.rng.int(1, 6)       # any Int from 1 to 6

def dice = random.seed(42)
dice.int(1, 6)             # the same Int on every run
```

The module is not for cryptography.
Its draws can be predicted from the engine's seed,
so never use it for passwords, tokens, keys, or anything else that must stay secret.

## `seed`

Makes a new engine from an Int seed.

```frost illustrative
random.seed(seed)
```

Any Int is a valid seed, including `0` and negative Ints.
Two engines made from the same seed make the same draws, in the same order, from every function.
The draws for a given seed stay the same within one version of Frost on one platform;
another version, or another platform, may draw differently.

```frost
def first = random.seed(2024)
def second = random.seed(2024)

first.shuffle(range(10)) == second.shuffle(range(10))
#= {result: true}
```

Each call makes a separate engine, even for the same seed: drawing from one does not advance another.
Raises an error if the seed is not an Int.

## `rng` {.type}

An engine: a Map of functions that draw pseudo-random values.

The type takes its name from the module's own engine, `random.rng`;
[`seed`] makes others.
An engine's functions are listed below as `rng.int` and so on,
and each works the same on every engine.

Call an engine's functions with `.`, as `dice.int(1, 6)`.
Each draw advances the engine's generator.
Binding an engine to another name does not copy it:
both names refer to the same engine, and a draw from either advances it.
Here `b` gets the second draw, not a fresh first one:

```frost
def a = random.seed(5)
def b = a
def fresh = random.seed(5)

[a.int(1, 100), b.int(1, 100)] == [fresh.int(1, 100), fresh.int(1, 100)]
#= {result: true}
```

`random.rng` is ready to use without a seed.
Everything that imports `std.random` shares it.
Its seed comes from the operating system's randomness, so its draws differ from one run to the next.
(The host running the script may give it a fixed seed instead.)
It can also be imported on its own, as the same engine:

```frost illustrative
def rng = import('std.random.rng')

rng.choice(['heads', 'tails'])
```

### `rng.int`

Draws an Int from a range, including both ends.

```frost illustrative
rng.int(low, high)
```

Every Int from `low` to `high` is equally likely.
If `low` equals `high`, the draw is always that Int.
Raises an error if either is not an Int, or if `low` is greater than `high`.

```frost
def dice = random.seed(42)

range(3) @ map(fn _ -> dice.int(1, 6))
#= {result: [5, 3, 5]}
```

### `rng.float`

Draws a Float from a range, including both ends.

```frost illustrative
rng.float(low, high)
```

`low` and `high` may each be an Int or a Float, and the draw is always a Float.
The draws are spread evenly from `low` to `high`.
If `low` equals `high`, the draw is always that value, as a Float.
Raises an error if either is not an Int or a Float, or if `low` is greater than `high`.

```frost
def x = random.seed(4).float(2.5, 3.5)

x >= 2.5 and x <= 3.5
#= {result: true}
```

```frost
random.seed(4).float(1, 1)
#= {result: 1.0}
```

### `rng.bool`

Draws a Bool.

```frost illustrative
rng.bool()
rng.bool(probability)
```

With no argument, `true` and `false` are equally likely.
With `probability`, an Int or a Float from 0 to 1, the draw is `true` with that probability:
`rng.bool(0.9)` is `true` about nine times in ten, `rng.bool(0)` is never `true`, and `rng.bool(1)` is always `true`.
Raises an error if `probability` is not an Int or a Float, or is outside 0 to 1.

```frost
def coin = random.seed(3)

range(4) @ map(fn _ -> coin.bool())
#= {result: [true, true, false, true]}
```

### `rng.choice`

Draws one element of an Array.

```frost illustrative
rng.choice(array)
```

Every position in `array` is equally likely to be chosen.
Raises an error if `array` is not an Array, or is empty.

```frost
random.seed(11).choice(['rock', 'paper', 'scissors'])
#= {result: 'scissors'}
```

To draw several elements without repeats, use [`rng.sample`].

### `rng.sample`

Draws `count` elements of an Array, each from a different position.

```frost illustrative
rng.sample(array, count)
```

Every choice of positions is equally likely.
If `array` holds equal elements, the sample may too.
A `count` of `0` gives an empty Array.
The order of the sample is unspecified, and not every order is equally likely:
to put the sample in a random order, pass it to [`rng.shuffle`].
Raises an error if `array` is not an Array, or if `count` is not an Int from 0 to the length of `array`.

```frost
random.seed(8).sample(['ace', 'king', 'queen', 'jack', 'ten'], 2)
#= {result: ['ten', 'king']}
```

To draw one element, use [`rng.choice`].

### `rng.shuffle`

Returns an Array's elements in a random order.

```frost illustrative
rng.shuffle(array)
```

Every order is equally likely.
The result has the same length as `array` and the same elements, equal elements included.
An empty Array gives an empty Array.
Raises an error if `array` is not an Array.

```frost
random.seed(2024).shuffle(['a', 'b', 'c', 'd', 'e'])
#= {result: ['c', 'a', 'e', 'b', 'd']}
```

To put an Array's elements in order instead, use [`global@sorted`].
