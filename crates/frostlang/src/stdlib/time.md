# Time

The `std.time` module converts between Int microseconds, Frost's one unit of time, and everyday units such as seconds and days.
It does not read the clock.
For the current time, or to sleep, see [`std.os`], which also uses Int microseconds.

```frost illustrative
def time = import('std.time')
```

A duration is an Int count of microseconds (millionths of a second).
A point in time, as [`std.os.now`] returns it, is the duration since the Unix epoch.
Both are plain Ints, so `+`, `-`, `<`, and the like work on them directly:

```frost
def timeout = time.hours(1) + time.minutes(30)

[timeout, timeout > time.hours(1)]
#= {result: [5400000000, true]}
```

## Making a duration

These functions take a count of a unit and return that many units as Int microseconds.
The count is an Int or a Float, and can be negative.
A Float count rounds to the nearest microsecond.
A count exactly halfway between two microseconds rounds away from zero, as [`std.math.round`] does.

Each raises an error if the count is not an Int or a Float, or if the duration is longer than about 292,000 years in either direction, the Int range ([`lang.types.numbers`]).

### `milliseconds`

Returns a number of milliseconds as Int microseconds.

```frost illustrative
time.milliseconds(count)
```

### `seconds`

Returns a number of seconds as Int microseconds.

```frost illustrative
time.seconds(count)
```

```frost
time.seconds(1.5)
#= {result: 1500000}
```

### `minutes`

Returns a number of minutes as Int microseconds.

```frost illustrative
time.minutes(count)
```

### `hours`

Returns a number of hours as Int microseconds.

```frost illustrative
time.hours(count)
```

### `days`

Returns a number of days as Int microseconds.

```frost illustrative
time.days(count)
```

A day is always 24 hours.

### `weeks`

Returns a number of weeks as Int microseconds.

```frost illustrative
time.weeks(count)
```

## Reading a duration

These functions take a duration in Int microseconds and return it as a Float count of a unit.
The duration can be negative.
Each raises an error if the duration is not an Int.
A Float, even a whole one such as `2.0`, raises an error too.
For a whole count, round the result with [`std.math.floor`] or another rounding function from [`std.math`].

A Float holds about 16 significant digits ([`lang.types.numbers`]), so for a duration longer than about 285 years the result may not be exact to the microsecond.

### `as_milliseconds`

Returns a duration in Int microseconds as a Float count of milliseconds.

```frost illustrative
time.as_milliseconds(duration)
```

### `as_seconds`

Returns a duration in Int microseconds as a Float count of seconds.

```frost illustrative
time.as_seconds(duration)
```

```frost
time.as_seconds(time.minutes(2))
#= {result: 120.0}
```

### `as_minutes`

Returns a duration in Int microseconds as a Float count of minutes.

```frost illustrative
time.as_minutes(duration)
```

### `as_hours`

Returns a duration in Int microseconds as a Float count of hours.

```frost illustrative
time.as_hours(duration)
```

### `as_days`

Returns a duration in Int microseconds as a Float count of days, each 24 hours.

```frost illustrative
time.as_days(duration)
```

### `as_weeks`

Returns a duration in Int microseconds as a Float count of weeks.

```frost illustrative
time.as_weeks(duration)
```
