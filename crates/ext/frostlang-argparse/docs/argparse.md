# ext.argparse

The `ext.argparse` module reads a script's command line: its flags, options, positional arguments, and subcommands.
A script describes the command line it takes in a Map, its spec, and [`parse`] checks what the user typed against it and generates help from it.

```frost illustrative
def argparse = import('ext.argparse')
```

`ext.argparse` is available where the host running the script installs it, as the `frost` command does.

A script passes `parse` its command line and its spec, and matches on the outcome.
The `frost` command binds the command line as `args` ([`lang.overview`]):

```frost illustrative
def spec = {
    name: 'greet',
    description: 'Greet someone',
    flags: {shout: {short: 's', description: 'Greet loudly'}},
    options: {greeting: {short: 'g', default: 'Hello', description: 'What to say'}},
    positionals: [{name: 'who', description: 'Whom to greet'}],
}

defn greet(options) -> {
    def line = $'${options.greeting}, ${options.who}!'
    print(if options.shout: to_upper(line) else: line)
}

match argparse.parse(args, spec) {
    {value} => greet(value),
    {help: text} | {version: text} => print(text),
    {error: message} => fatal({message, code: 2}),
}
```

Run as `greet -s -g Hi Ada`, it prints `HI, ADA!`.
Run as `greet --help`, it prints help generated from the spec.
Run as `greet`, without `who`, it ends the script with [`global@fatal`].
`fatal` suits a usage error: it stops the run with the message, which the host reports to the user.

## `parse`

Parses a command line as a spec describes it.

```frost signature
argparse.parse(args, spec)
```

`args` is an Array of Strings: the program's name, then its arguments, as the `frost` command's `args` is.
`spec` is a Map describing the command line, as the sections below explain.

`parse` returns a Map with exactly one of these keys:

- `value`: the command line is valid. `value` is a Map of what the command line gives each argument, by name.
- `help`: the command line asked for help, with `--help` or `-h`. `help` is the help text.
- `version`: the command line asked for the version, with `--version` or `-V`. `version` is a String such as `tool 1.2.0`: the program's name, a space, and the spec's `version`.
- `error`: the command line is not valid. `error` is a String saying why, and how to get help, for the script to show its user.

The help, version, and error Strings are plain text, ready to print, without a final newline.

```frost
def spec = {
    flags: {verbose: {short: 'v'}},
    options: {level: {default: 'low'}},
    positionals: [{name: 'file'}],
}

argparse.parse(['tool', '-v', 'notes.txt'], spec)
#= {result: {value: {verbose: true, level: 'low', file: 'notes.txt'}}}
```

The `value` Map holds every argument the spec describes, whether or not the command line gave it:

- A flag is `true` if given, and `false` if not.
- An option or positional argument is the text given for it, or what its `parse` function makes of that text.
  When not given, it is its `default`, also passed through `parse`, or `null` if it has no `default`.
- A `repeatable` option or a `many` positional argument is an Array of the values given, in order. It may be empty.
- With subcommands, `command` holds the chosen subcommand.

`parse` returns a command line that is not valid as an `error` outcome, since it is the user's mistake:

```frost
def outcome = argparse.parse(['tool'], {positionals: [{name: 'file'}]})

outcome @ keys()
#= {result: ['error']}
```

`--help` and `-h` ask for help wherever they appear, once the arguments before them are valid:
`tool --help --bogus` gives help, while `tool --bogus --help` gives an `error`.

A spec that is not valid is a mistake in the script, so `parse` raises an error.
It raises an error if `args` is empty or not an Array of Strings, or if `spec` is not valid.

```frost
# `long` is not a key a flag takes
argparse.parse(['tool'], {flags: {verbose: {long: 'v'}}})
#= {raises: 'valid'}
```

## The spec

A spec is a Map.
Every key is optional, and the empty spec, `{}`, describes a program that takes no arguments.

| Key | Holds |
|---|---|
| `name` | The program's name, a String, for the help and errors. Without it, the name is the file name in the first element of `args`. |
| `description` | A String for the top of the help. |
| `version` | A String. With it, `--version` and `-V` ask for the version (see [`parse`]). |
| `epilog` | A String for the end of the help, after the options, such as examples of use. |
| `flags` | A Map of flags, by name. |
| `options` | A Map of options, by name. |
| `positionals` | An Array of positional arguments, in order. |
| `commands` | A Map of subcommands, by name. |

Each key of a spec, or of a flag, option, positional argument, or subcommand in it, holds the type its table gives.
A key holding `null`, or a key the tables do not list, makes the spec invalid.

The first element of `args`, `/usr/local/bin/tool`, gives the name `tool`:

```frost
def outcome = argparse.parse(['/usr/local/bin/tool', '--version'], {version: '1.2.0'})

outcome.version
#= {result: 'tool 1.2.0'}
```

### Flags

A flag is a switch, given or not, such as `--verbose`.
Each entry of `flags` maps a flag's name to a Map of these keys, all optional:

| Key | Holds |
|---|---|
| `short` | One ASCII letter, given after `-`: `'v'` for `-v`. |
| `description` | A String for the help. |
| `hidden` | A Bool. `true` leaves the flag out of the help, though it works all the same. |

A flag's name follows the rules in Names, below.
On the command line, the name follows `--`, with each `_` written as `-`: a flag named `dry_run` is given as `--dry-run`.
A long name must be written in full: `--verb` does not give `verbose`.
Short flags combine: `-va` gives both `-v` and `-a`.
Giving a flag twice makes the command line invalid.

```frost
def spec = {
    flags: {verbose: {short: 'v'}, all: {short: 'a'}, dry_run: {}},
}

argparse.parse(['tool', '-va', '--dry-run'], spec).value
#= {result: {verbose: true, all: true, dry_run: true}}
```

### Options

An option takes a value, such as `--level high`.
Each entry of `options` maps an option's name to a Map of these keys, all optional:

| Key | Holds |
|---|---|
| `short` | One ASCII letter, as a flag's. |
| `description` | A String for the help. |
| `hidden` | A Bool, as a flag's. |
| `required` | A Bool. `true` means the command line must give the option. |
| `default` | A String, used when the command line does not give the option. A `parse` function parses it as it would given text. |
| `repeatable` | A Bool. `true` lets the command line give the option more than once. |
| `choices` | An Array of Strings: the only values the option accepts. |
| `value_name` | A String naming the option's value in the help. Without it, the help uses the option's name. |
| `parse` | A Function that makes the option's value from its text (see Parsing values, below). |

An option's name follows the same rules as a flag's, and is given on the command line as a flag's is.
An option with a `default` cannot also be `required: true` or `repeatable: true`: either makes the spec invalid.
A `repeatable` option that is also `required: true` must be given at least once.
`choices` must have at least one String, with no duplicates, and must include the `default`, if there is one.
A value is accepted only if it is exactly one of the `choices`, case included.

An option's value follows it in any of these forms: `--level high`, `--level=high`, `-l high`, `-lhigh`, or `-l=high`.
A short option may end a group of short flags: `-vl high`.
A value that begins with `-` must be joined to its option, as in `--level=-x` or `-l-x`.
A negative number, such as `-5`, may also follow as a separate item; like any value, it is text until `parse` converts it.
Giving an option that is not `repeatable` twice makes the command line invalid.

```frost
def spec = {
    options: {
        level: {short: 'l', choices: ['low', 'high'], default: 'low'},
        tag: {short: 't', repeatable: true},
        offset: {},
    },
}

argparse.parse(['tool', '-t', 'a', '--tag=b', '--offset', '-5', '-lhigh'], spec).value
#= {result: {level: 'high', tag: ['a', 'b'], offset: '-5'}}
```

### Positional arguments

A positional argument is known by its place on the command line.
`positionals` is an Array of Maps, one per positional argument, in order, each with these keys:

| Key | Holds |
|---|---|
| `name` | Its name, a String. The only key that is not optional. |
| `description` | A String for the help. |
| `hidden` | A Bool, as a flag's. |
| `required` | A Bool: `true` unless the argument has a `default`. |
| `default` | A String, used when the command line does not give the argument, and parsed as an option's is. |
| `many` | A Bool. `true` makes it take every remaining value: at least one, unless it is `required: false`. |
| `choices` | An Array of Strings, as an option's. |
| `parse` | A Function that makes the argument's value from its text (see Parsing values, below). |

Only the last positional argument may be `many`.
A required positional argument cannot follow one that is not required.
A positional argument with a `default` cannot also be `required: true` or `many: true`.

Flags and options may come before, between, or after positional arguments.
A `--` alone ends the flags and options: every item after it is a positional argument, even one beginning with `-`.
A `-` alone is a positional argument, often used to mean standard input.

```frost
def spec = {
    flags: {verbose: {short: 'v'}},
    positionals: [
        {name: 'source'},
        {name: 'mode', default: 'copy'},
        {name: 'rest', many: true, required: false},
    ],
}

[
    # `mode` takes its default, and `rest` is empty
    argparse.parse(['tool', 'a.txt'], spec).value,

    # a flag between positional arguments; `rest` takes the remaining values
    argparse.parse(['tool', 'a.txt', '-v', 'move', 'b', 'c'], spec).value,

    # after `--`, `-v` is a positional argument
    argparse.parse(['tool', '--', '-v'], spec).value,
]
#= {result: [
#=     {verbose: false, source: 'a.txt', mode: 'copy', rest: []},
#=     {verbose: true, source: 'a.txt', mode: 'move', rest: ['b', 'c']},
#=     {verbose: false, source: '-v', mode: 'copy', rest: []},
#= ]}
```

### Subcommands

A subcommand gives a program several commands, each with its own arguments, as `git commit` and `git push` are commands of `git`.
A subcommand is named by its key in `commands`.
Its spec takes the same keys as a program's spec, other than `name`, plus `hidden`:
a Bool, where `true` leaves the subcommand out of its parent's list of commands in the help, though it works all the same.

A spec with subcommands takes no `positionals`, and its command line must choose one of them.
Choosing none makes the command line invalid.
Subcommands may nest up to 32 deep; deeper nesting makes the spec invalid.

The program's own flags and options come before the subcommand's name, and the subcommand's after it.
A subcommand's arguments are its own, and may reuse the names of its parent's.
`value.command` is a Map with one key, the chosen subcommand's name, holding that subcommand's `value`:

```frost
def spec = {
    flags: {quiet: {short: 'q'}},
    commands: {
        add: {positionals: [{name: 'item'}]},
        done: {positionals: [{name: 'ids', many: true}]},
    },
}

argparse.parse(['todo', '-q', 'add', 'buy milk'], spec).value
#= {result: {quiet: true, command: {add: {item: 'buy milk'}}}}
```

A script matches on the chosen subcommand's name:

```frost
def spec = {
    commands: {
        add: {
            options: {priority: {short: 'p', choices: ['low', 'high'], default: 'low'}},
            positionals: [{name: 'item'}],
        },
        done: {positionals: [{name: 'ids', many: true}]},
    },
}

defn run(command_line) -> match argparse.parse(command_line, spec) {
    {value: {command: {add}}} => $'adding ${add.item} at ${add.priority} priority',
    {value: {command: {done}}} => $'done: ${done.ids @ join(', ')}',
    {help: text} | {version: text} | {error: text} => text,
}

[run(['todo', 'add', '-p', 'high', 'buy milk']), run(['todo', 'done', '3', '4'])]
#= {result: ['adding buy milk at high priority', 'done: 3, 4']}
```

Each subcommand has its own help, asked for with `--help` after its name, as in `todo add --help`, and its own `epilog`.
A subcommand has `--version` and `-V` only if its own spec has a `version`.
They show the names from the program down to the subcommand, joined by `-`, then the subcommand's `version`, as in `todo-add 0.2`.

### Names

A flag's or option's name is ASCII letters, digits, and `_`, not starting with `_`.
A positional argument's or subcommand's name is ASCII letters, digits, `-`, and `_`, not starting with `-`.
Short names are case-sensitive: `-v` and `-V` are different flags.

Within one command, no two arguments share a name or a short name.
Every command has `--help` and `-h` built in, so no argument in its spec may be named `help` or have the short name `h`.
A command with a `version` also has `--version` and `-V`, so no argument in its spec may be named `version` or have the short name `V`.
A command with subcommands cannot name a flag or option `command`, since `command` holds the chosen subcommand.
A spec that breaks any of these rules is invalid.

## Parsing values

An option or positional argument with a `parse` function passes it the text of each of its values, and takes what it returns as the value.
The function is called with one argument, the text.
It may return any value; only `null` rejects the text.

- If the function returns `null` for text from the command line, the command line is not valid: the outcome is `error`.
- A `default` is parsed when the argument takes it.
  If the function returns `null` for it, [`argparse.parse`](frost:parse) raises an error.
  A `default` that is not taken is not parsed, so a bad one goes unnoticed until it is taken.
- An error the function raises is raised by [`argparse.parse`](frost:parse).

`choices` are checked against the text before the function runs.
The function runs only once the rest of the command line is valid, and never for help or the version.

Conversions such as [`global@to_int`] and [`global@to_float`] work as `parse` directly, since each returns `null` for text it cannot convert.
A script's own function can also check what it accepts, here with [`global@and_then`], which calls a function on a value unless it is `null`:

```frost
defn positive_int(text) -> to_int(text) @ and_then(fn n -> if n > 0: n else: null)

def spec = {
    options: {retries: {short: 'r', default: '3', parse: positive_int}},
    positionals: [{name: 'count', parse: to_int}],
}

[
    argparse.parse(['fetch', '-r', '5', '10'], spec).value,

    # the default '3' is parsed too
    argparse.parse(['fetch', '10'], spec).value,

    # `positive_int` rejects '0'
    argparse.parse(['fetch', '-r', '0', '10'], spec) @ keys(),
]
#= {result: [{retries: 5, count: 10}, {retries: 3, count: 10}, ['error']]}
```

## Help

The help is generated from the spec.
It begins with the `description` and a usage line.
It then lists the positional arguments (or the subcommands), then the flags and options, each with its `description`.
Flags and options are listed together, sorted by name, followed by the built-in help and version.
An option's or positional argument's help shows its `default` and its `choices`.
The `epilog`, if any, ends the help.
Angle brackets mark a required value, square brackets an optional one, and `...` one that repeats.
