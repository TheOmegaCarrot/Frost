# Running scripts

How the fixture runs a script, keeping [`game.score`] and [the game's own page](frost:host.game).

## Starting

The fixture runs the script it is given, after [its arguments](frost:host.running.arguments).

```frost
1 + 1
#= {result: 2}
```

## Stopping

It stops when the script ends, as [starting](frost:host.running#starting) says, and as [`lang.overview`] tells of every script.
