# Datetime

The `ext.datetime` module works with dates, times, and time zones.
It turns instants into calendar dates and times and back, reads and writes them as text, and reads and writes durations as text.
It is an extension: a host installs it, and the `frost` command installs every first-party extension.

```frost illustrative
def datetime = import('ext.datetime')
```

Frost measures time in Int microseconds.
A duration is a count of microseconds, and a point in time is the count since the Unix epoch.
[`std.time`] builds and reads durations; this module adds the calendar and time zones.

Arithmetic stays with Ints.
To find how long lies between two times, subtract their instants:

```frost
def time = import('std.time')

def departs = datetime.instant('2024-03-16T14:30:00Z')
def arrives = datetime.instant('2024-03-17T09:00:00+09:00')

time.as_hours(arrives - departs)
#= {result: 9.5}
```

To move a time by two hours, add `time.hours(2)` to its instant:

```frost
def time = import('std.time')

def start = datetime.instant('2024-03-16T14:30:00Z')

datetime.to_string(start + time.hours(2), 'UTC')
#= {result: '2024-03-16T16:30:00+00:00'}
```

## Time values

Every function that takes a time value accepts it in any of three forms:

- An **instant**: Int microseconds since the Unix epoch, as [`std.os.now`] returns.
- **Components**: a Map of calendar fields, such as `{year: 2024, month: 3, day: 16}`.
- **Text** in a standard form, such as `'2024-03-16'` or `'2024-03-16T14:30:00Z'`.

Here the same moment is given in each form:

```frost
[
    datetime.instant(1710599400000000),
    datetime.instant({year: 2024, month: 3, day: 16, hour: 14, minute: 30, offset: 0}),
    datetime.instant('2024-03-16T14:30:00Z'),
]
#= {result: [1710599400000000, 1710599400000000, 1710599400000000]}
```

A time value of any other type raises an error.
Text that is not a time value gives `null` instead, as described under Text below.

### Components

A components Map holds these keys:

| Key | Holds |
|---|---|
| `year` | an Int from -9999 to 9999 |
| `month` | an Int from 1 to 12 |
| `day` | an Int from 1 to the last day of the month |
| `hour` | an Int from 0 to 23 |
| `minute` | an Int from 0 to 59 |
| `second` | an Int from 0 to 59 |
| `microsecond` | an Int from 0 to 999999 |
| `offset` | Int microseconds east of UTC, negative for west: a whole number of seconds, less than 26 hours either way |
| `zone` | the name of a time zone, such as `'America/New_York'` |

Which keys are present decides the kind of value:

- `year`, `month`, and `day` make a **date**. A date needs all three.
- `hour`, `minute`, `second`, and `microsecond` make a **time of day**. A time of day needs `hour`; the others default to 0.
- A date's keys and a time of day's keys together make a **datetime**. A datetime may also have an `offset`, a `zone`, or both.

A function raises an error if a Map is not valid components: a key outside the table, a value of the wrong type or outside its range, a date or time of day missing a key it needs, neither a date nor a time of day, or an `offset` or a `zone` without both a date and a time of day.

A function that returns components, such as [`components`], gives every key of the value's kind, defaults included.
A datetime with an offset or a zone always comes back with `offset`, and with `zone` only if a zone was named.

Components are an ordinary Map, so a script can build one, or change one with `+`, where the right-hand Map's keys replace the left's:

```frost
def date = datetime.components('2024-03-16')

datetime.to_string(date + {day: 1})
#= {result: '2024-03-01'}
```

### Text

Text in a standard form (an ISO 8601 calendar date or time, RFC 3339, or RFC 9557) is a time value:

| Text | Kind |
|---|---|
| `'2024-03-16'` | a date |
| `'14:30'`, `'14:30:05.25'` | a time of day |
| `'2024-03-16T14:30'` | a datetime |
| `'2024-03-16T14:30:00Z'`, `'2024-03-16T09:30:00-05:00'` | a datetime at an offset; `Z` is the offset 0 |
| `'2024-03-16T10:30[America/New_York]'` | a datetime in a zone |
| `'2024-03-16T10:30:00-04:00[America/New_York]'` | a datetime at an offset, in a zone |

A space may take the place of the `T` between the date and the time, as in `'2024-03-16 14:30'`.

Every function that takes a time value returns `null` for text that is not one, except [`before`], which raises an error.
That covers text in no standard form, and text in a standard form that names no real date or time, such as February 30:

```frost
[datetime.components('yesterday'), datetime.components('2024-02-30')]
#= {result: [null, null]}
```

### The timeline and the wall clock

Every time value is one of two sorts:

- An instant, and a datetime with an offset or a zone, are **on the timeline**: each is one exact moment, the same everywhere.
- A date, a time of day, and a datetime with neither an offset nor a zone are **wall-clock values**: each is what a calendar or a clock reads, which becomes a moment only once a zone places it.

An offset fixes a datetime's moment: `'2024-03-16T14:30:00Z'` is 14:30 UTC.
A zone without an offset places a datetime by that zone's rules: `'2024-03-16T10:30[America/New_York]'` is 10:30 in New York.
When a datetime has both, the offset decides the moment and the zone decides how it is shown.
`'2024-03-16T14:30:00Z[America/New_York]'` is still 14:30 UTC, shown as 10:30 in New York:

```frost
datetime.to_string('2024-03-16T14:30:00Z[America/New_York]')
#= {result: '2024-03-16T10:30:00-04:00'}
```

The offset must be one the zone has at that time, and a Map where they disagree raises an error.
This can happen after changing the date of components that have both, since a zone's offset in January may not be its offset in July:

```frost
def january = datetime.components('2024-01-15T12:00[America/New_York]')

datetime.instant(january + {month: 7})
#= {raises: 'offset'}
```

To let the zone give the offset again, remove the `offset` key with [`global@dissoc`]:

```frost
def january = datetime.components('2024-01-15T12:00[America/New_York]')
def july = january + {month: 7}

datetime.to_string(july @ dissoc('offset'))
#= {result: '2024-07-15T12:00:00-04:00'}
```

Text where the offset and the zone disagree is not a time value.

### Range and precision

Years run from -9999 to 9999.
An instant runs from `-009999-01-02T01:59:59Z` to `9999-12-30T22:00:00.999999Z`, so that every instant has a date at every offset.
A function raises an error if a time value would be a moment outside that range: an Int, a components Map on the timeline, or a wall-clock value the function places in a zone.
Text on the timeline outside that range is not a time value.

Times have microsecond precision; text with a finer fraction of a second is truncated.

## Time zones

A function with a `zone` parameter takes either:

- The name of a time zone in the IANA Time Zone Database, such as `'America/New_York'`, `'Asia/Tokyo'`, or `'UTC'`.
  A name matches regardless of case; results spell it as the database does.
- A fixed offset, in the same form as the `offset` component.
  [`std.time`] builds one: `time.hours(-5)` is five hours west of UTC.

A function raises an error if `zone` is not a String or an Int, names no known zone, or is not a valid offset.

`zone` acts on the two sorts of time value differently:

- A value on the timeline is converted to that zone: its fields become the date and time shown there.
- A wall-clock value is placed in that zone and becomes a moment: a datetime at that time there, and a date at the start of its day there.

```frost
def time = import('std.time')

def moment = '2024-03-16T14:30:00Z'

[datetime.to_string(moment, 'Asia/Tokyo'), datetime.to_string(moment, time.hours(-5))]
#= {result: ['2024-03-16T23:30:00+09:00', '2024-03-16T09:30:00-05:00']}
```

A time of day has no date, so it cannot be placed: given a `zone`, every function raises an error for a time of day.

Without `zone`, a value is left as it is, unless the function must turn an instant into calendar fields, or turn a wall-clock value into a moment.
In those cases it uses the local zone: the time zone of the system running the script ([`local_zone`]).
If that zone has no IANA name, a value converted to it has an `offset` but no `zone`.

A result has a zone only if the zone it is in has a name, whether that zone came from the `zone` argument, the value, or the local zone; an offset, even 0, has no name.

### Daylight saving time

Where a zone sets its clocks back, a wall-clock time occurs twice.
The first occurrence is used, unless an `offset` given with the zone belongs to the second.
Where a zone sets its clocks forward, a wall-clock time is skipped, and moves forward by the length of the gap.
In New York in 2024, 01:30 occurred twice on November 3, and 02:30 was skipped on March 10:

```frost
[
    datetime.to_string('2024-11-03T01:30', 'America/New_York'),       # the first 01:30
    datetime.to_string('2024-11-03T01:30-05:00[America/New_York]'),   # the second 01:30
    datetime.to_string('2024-03-10T02:30', 'America/New_York'),       # skipped, so moved an hour on
]
#= {result: ['2024-11-03T01:30:00-04:00', '2024-11-03T01:30:00-05:00', '2024-03-10T03:30:00-04:00']}
```

A day in such a zone is not always 24 hours long.
Adding `time.days(1)` to an instant moves it 24 hours, which across a change of clocks lands on a different wall-clock time the next day.

### Offsets with seconds

Some historical offsets have seconds: before 1883, New York was 4 hours, 56 minutes, and 2 seconds behind UTC.
Text this module writes keeps those seconds, even though RFC 3339 has no place for them:

```frost
datetime.to_string('1880-01-01T12:00[America/New_York]')
#= {result: '1880-01-01T12:00:00-04:56:02'}
```

Text that names the zone may round such an offset to the minute, as many other programs write it; a Map must give it exactly.

## Converting

### `components`

Returns the components of a time value.

```frost illustrative
datetime.components(value)
datetime.components(value, zone)
```

The result has every key of the value's kind.
Without `zone`, an instant is converted to the local zone, and any other value keeps its own fields.
`zone` converts or places the value, as described under Time zones above.

```frost
datetime.components(1710599400000000, 'America/New_York')
#= {result: {year: 2024, month: 3, day: 16, hour: 10, minute: 30, second: 0, microsecond: 0, offset: -14400000000, zone: 'America/New_York'}}
```

Text gives the components of its own kind, with the defaults filled in:

```frost
datetime.components('09:05')
#= {result: {hour: 9, minute: 5, second: 0, microsecond: 0}}
```

For the day of the week, use [`weekday`].

### `instant`

Returns the moment a time value refers to, as Int microseconds since the Unix epoch.

```frost illustrative
datetime.instant(value)
datetime.instant(value, zone)
```

`zone` matters only for a wall-clock value: a datetime is read as clock time in `zone`, and a date as the start of its day there.
Without `zone`, the local zone is used.
Raises an error if `value` is a time of day.

```frost
datetime.instant('2024-03-16', 'Asia/Tokyo')
#= {result: 1710514800000000}
```

## Text

These functions write a time value as standard text, which the other functions read back.
To write in another form, use [`format`].

### `to_string`

Returns a time value as text in the standard form of its kind.

```frost illustrative
datetime.to_string(value)
datetime.to_string(value, zone)
```

A wall-clock value is written in ISO 8601, with no offset.
A value on the timeline is written in RFC 3339, with its offset.
A fraction of a second appears only when it is not zero.
`zone` acts as for [`components`]: without it, an instant is written in the local zone.

```frost
[
    datetime.to_string({year: 2024, month: 3, day: 16}),
    datetime.to_string({hour: 9, minute: 5, microsecond: 500000}),
    datetime.to_string('2024-03-16 14:30'),
    datetime.to_string(1710599400000000, 'America/New_York'),
]
#= {result: ['2024-03-16', '09:05:00.5', '2024-03-16T14:30:00', '2024-03-16T10:30:00-04:00']}
```

The zone's name is not written; [`to_rfc9557`] writes it.

### `to_rfc3339`

Returns a time value as an RFC 3339 timestamp, such as `'2024-03-16T10:30:00-04:00'`.

```frost illustrative
datetime.to_rfc3339(value)
datetime.to_rfc3339(value, zone)
```

The result always has an offset: it is the form to use for timestamps that other programs read.
A wall-clock value is placed in `zone`, or in the local zone without one, as [`instant`] places it.
Raises an error if `value` is a time of day.

```frost
datetime.to_rfc3339('2024-03-16T10:30', 'America/New_York')
#= {result: '2024-03-16T10:30:00-04:00'}
```

### `to_rfc9557`

Returns a time value as an RFC 3339 timestamp with the zone's name added in brackets, as RFC 9557 allows.

```frost illustrative
datetime.to_rfc9557(value)
datetime.to_rfc9557(value, zone)
```

Use it where the zone matters later: reading the text back keeps the zone and its rules.
Programs that read only RFC 3339 reject the bracketed name.
Where the zone the result is in has no name, such as a fixed offset, the result is the same as from [`to_rfc3339`].
A wall-clock value is placed as [`to_rfc3339`] places it.
Raises an error if `value` is a time of day.

```frost
[
    datetime.to_rfc9557(1710599400000000, 'America/New_York'),
    datetime.to_rfc9557('2024-03-16T14:30:00Z'),   # no zone named
]
#= {result: ['2024-03-16T10:30:00-04:00[America/New_York]', '2024-03-16T14:30:00+00:00']}
```

## Patterns

[`format`] and [`parse`] write and read text by a pattern, in the style of C's `strftime`.
A pattern is a String in which each `%` directive stands for a field, and every other character stands for itself:

```frost
datetime.format('2024-03-16', '%A, %B %-d, %Y')
#= {result: 'Saturday, March 16, 2024'}
```

The table is a curated list of the most used directives, not all of them, each shown for 2024-03-16 at 10:30:00.25 in New York:

| Directive | Writes | Example |
|---|---|---|
| `%Y` | the year | `2024` |
| `%y` | the year's last two digits | `24` |
| `%m` | the month, two digits | `03` |
| `%B`, `%b` | the month's name, in full or abbreviated | `March`, `Mar` |
| `%d` | the day of the month, two digits | `16` |
| `%e` | the day of the month, padded with a space | `16` |
| `%j` | the day of the year, three digits | `076` |
| `%A`, `%a` | the weekday's name, in full or abbreviated | `Saturday`, `Sat` |
| `%u` | the ISO weekday, 1 for Monday to 7 for Sunday | `6` |
| `%H` | the hour on a 24-hour clock, two digits | `10` |
| `%I` | the hour on a 12-hour clock, two digits | `10` |
| `%p` | `AM` or `PM` | `AM` |
| `%M` | the minute, two digits | `30` |
| `%S` | the second, two digits | `00` |
| `%f` | the fraction of a second, with no trailing zeros (`0` if it is zero) | `25` |
| `%.f` | `.` and the fraction of a second, or nothing if it is zero | `.25` |
| `%3f`, `%6f` | the fraction of a second, to exactly that many digits | `250`, `250000` |
| `%z`, `%:z` | the offset | `-0400`, `-04:00` |
| `%Q` | the zone's name, or with no zone the offset as `%z` writes it | `America/New_York` |
| `%Z` | the zone's abbreviation, or with no zone a short form of the offset, such as `+05` | `EDT` |
| `%s` | the instant, in whole seconds since the Unix epoch | `1710599400` |
| `%F` | the same as `%Y-%m-%d` | `2024-03-16` |
| `%T` | the same as `%H:%M:%S` | `10:30:00` |
| `%%` | a `%` | `%` |

A flag between the `%` and the letter adjusts what a directive writes: `-` drops the padding (`%-d` writes `5` for the fifth day), `_` pads with spaces, `0` pads with zeros, and `^` writes letters in upper case (`%^A` writes `SATURDAY`).

### `format`

Writes a time value as text, by a pattern.

```frost illustrative
datetime.format(value, pattern)
datetime.format(value, pattern, zone)
```

`zone` acts as for [`components`]: without it, an instant is written in the local zone.
Raises an error if `pattern` is not a String, holds an unknown directive, or holds a directive the value has no field for: a date has no hour, and a datetime with neither an offset nor a zone has no offset.

```frost
datetime.format(1710599400000000, '%Y-%m-%d %H:%M %Z', 'America/New_York')
#= {result: '2024-03-16 10:30 EDT'}
```

```frost
datetime.format('2024-03-16', '%H:%M')
#= {raises: 'pattern'}
```

### `parse`

Reads text by a pattern, returning its components, or `null` if the text does not match.

```frost illustrative
datetime.parse(text, pattern)
```

The pattern must match the whole of `text`.
The result is the kind of value the pattern's fields make: a date, a time of day, or a datetime, with an `offset` from `%z` and a `zone` from `%Q`.
`%Q` also reads an offset written as `%z` writes it, such as `+0900`, which gives an `offset` and no `zone`.
With `%s`, the result is a datetime, with the offset from `%z` and the zone from `%Q` where the pattern has them, or the offset 0 if it has neither.

When reading:

- Numbers need no padding: `%d` reads `5` as well as `05`.
- Names of months and weekdays, and `AM` and `PM`, match regardless of case.
- `%y` reads `69` to `99` as 1969 to 1999, and `00` to `68` as 2000 to 2068.

The result is also `null` when the text matches but names no real date or time: a February 30, a weekday that disagrees with the date, a zone name the database does not have, or an offset the zone did not have at that time.

```frost
[
    datetime.parse('16/03/2024', '%d/%m/%Y'),
    datetime.parse('9:05 pm', '%I:%M %p'),
    datetime.parse('30/02/2024', '%d/%m/%Y'),
]
#= {result: [{year: 2024, month: 3, day: 16}, {hour: 21, minute: 5, second: 0, microsecond: 0}, null]}
```

Raises an error if `text` or `pattern` is not a String, or if `pattern` cannot give a complete value.
A pattern must have:

- a date (such as `%Y`, `%m`, and `%d`, or `%Y` and `%j`), a time of day (an hour, `%H` or `%I`), or `%s`;
- both a date and a time of day, or `%s`, if it has `%z` or `%Q`;
- no fraction of a second, if it has `%s`;
- no unknown directive, and no `%Z`, since an abbreviation such as `EST` belongs to more than one zone.

```frost
# a year and a month, but no day
datetime.parse('2024-03', '%Y-%m')
#= {raises: 'pattern'}
```

## Calendar

### `weekday`

Returns the ISO weekday of a time value's date, from 1 for Monday to 7 for Sunday.

```frost illustrative
datetime.weekday(value)
datetime.weekday(value, zone)
```

For a value on the timeline, the weekday is the one in `zone`.
Without `zone`, an instant's weekday is the one in the local zone, and a datetime's is the one of its own date.
For a wall-clock value, it is the weekday of its own date, whatever the `zone`.
Raises an error if `value` is a time of day.

At 20:00 UTC on a Saturday, it is already Sunday in Tokyo:

```frost
def moment = '2024-03-16T20:00:00Z'

[datetime.weekday(moment, 'UTC'), datetime.weekday(moment, 'Asia/Tokyo')]
#= {result: [6, 7]}
```

For the weekday's name, use [`format`] with `%A`.

### `before`

Returns whether one time value comes before another.

```frost illustrative
datetime.before(value, other)
```

Two values on the timeline compare as moments, whatever their offsets and zones.
Two wall-clock values of the same kind (two dates, two times of day, or two datetimes) compare by their fields.
Pass `before` to [`global@sorted`] to sort time values; here they sort by moment, not by the text:

```frost
sorted(['2024-03-16T12:00:00+09:00', '2024-03-16T00:00:00Z', '2024-03-15T20:00:00-05:00'], datetime.before)
#= {result: ['2024-03-16T00:00:00Z', '2024-03-15T20:00:00-05:00', '2024-03-16T12:00:00+09:00']}
```

Raises an error for a wall-clock value against one on the timeline (place the wall-clock value with [`instant`] first), and for two wall-clock values of different kinds, such as a date and a datetime.
Unlike the other functions, `before` also raises an error for text that is not a time value, so that sorting never meets a missing value.

```frost
datetime.before('2024-03-16', 1710599400000000)
#= {raises: 'cannot order'}
```

### `local_zone`

Returns the IANA name of the local zone, the time zone of the system running the script, such as `'Europe/Paris'`.

```frost illustrative
datetime.local_zone()
```

Returns `null` if the system's time zone has no IANA name.

## Durations

These functions read and write durations, in Int microseconds, as text a person would write.
[`std.time`] builds durations from numbers and reads them back as numbers.
A day is always 24 hours and a week 7 days.
Months and years vary in length, so they are not durations; to move a date by months or years, change its `month` or `year` component.

### `parse_duration`

Returns the Int microseconds that duration text names, or `null` if the text is not a duration.
```frost illustrative
datetime.parse_duration(text)
```

`text` is one or more parts, each a number and a unit, such as `'1h 30m'` or `'2 days 4 hours'`:

- The parts run from the largest unit to the smallest, each unit at most once.
- A unit is spelled in lower case, either short or as a word. The canonical short spellings are `w`, `d`, `h`, `m`, `s`, `ms`, `us`, and `ns`, and the words are `weeks`, `days`, `hours`, `minutes`, `seconds`, `milliseconds`, `microseconds`, and `nanoseconds`, with their singulars. Other common spellings, such as `min`, `sec`, and `hr`, are read too.
- The space between a number and its unit, and between two parts, is optional.
- The last number may have a fraction if its unit is from hours down to microseconds, as in `'1.5h'`.
- A leading `-`, or a trailing `ago`, makes the duration negative.

Hours, minutes, and seconds may also be written `'1:30:00'`, and ISO 8601 durations, such as `'PT1H30M'` or `'P2D'`, are read too.

```frost
[
    datetime.parse_duration('1h 30m'),
    datetime.parse_duration('2 days 4 hours'),
    datetime.parse_duration('5m ago'),
    datetime.parse_duration('PT1H30M'),
    datetime.parse_duration('1 month'),   # months are not durations
]
#= {result: [5400000000, 187200000000, -300000000, 5400000000, null]}
```

The result is rounded to the nearest microsecond; a half rounds away from zero.
Text in hours and smaller units may reach as far as an Int does, about 292,000 years; text with days or weeks, about 20,000 years.
Text beyond that gives `null`.
Raises an error if `text` is not a String.
For a number of a single unit, [`std.time.hours`] and its kin build the duration directly.

### `format_duration`

Writes Int microseconds as duration text, such as `'1h 30m'`, which [`parse_duration`] reads back as the same duration.

```frost illustrative
datetime.format_duration(duration)
```

The units run from days down to microseconds, largest first, and units that are zero are left out.
A negative duration starts with `-`.
A duration longer than about 20,000 years is written in hours and smaller units.
Raises an error if `duration` is not an Int.

```frost
def time = import('std.time')

[
    datetime.format_duration(time.hours(1) + time.minutes(30)),
    datetime.format_duration(time.days(9) + time.milliseconds(1.5)),
    datetime.format_duration(time.seconds(-90)),
    datetime.format_duration(0),
]
#= {result: ['1h 30m', '9d 1ms 500us', '-1m 30s', '0s']}
```
