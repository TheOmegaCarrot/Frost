# Running scripts

How the fixture runs a script, keeping [`game.score`](../host/game.md#item.score) and [the game's own page](game.md).

## Starting {#section.starting}

The fixture runs the script it is given, after [its arguments](running/arguments.md).

```frost
1 + 1
# => 2
```

## Stopping {#section.stopping}

It stops when the script ends, as [starting](#section.starting) says, and as [`lang.overview`](../lang/overview.md) tells of every script.

## Referenced by

[`game`](../host/game.md), [`host.running.arguments`](running/arguments.md)
