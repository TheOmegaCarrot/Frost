# The frost command

The `frost` command runs Frost scripts from the command line: a script file, code written on the command line, or a script read from standard input.
It also checks scripts without running them, and starts interactive sessions.

This page describes the `frost` program only; other programs that embed Frost ([`lang.overview`]) document their own behavior.

## Running a script

`frost` takes a script in one of three forms, each followed by any arguments for the script:

```text
frost [OPTIONS] SCRIPT [ARGS...]
frost [OPTIONS] -e CODE [ARGS...]
frost [OPTIONS] - [ARGS...]
```

`SCRIPT` is the path of a script file.
`-e` runs `CODE` as the script.
`-` reads the script from standard input.
With no arguments at all, `frost` also reads its script from standard input, unless standard input is a terminal: then it starts an [interactive session](frost:host.frost#interactive-sessions).

```sh
frost greet.frst Ada
frost -e 'print(1 + 2)'
echo 'print(args)' | frost - one two
```

[Options](frost:host.frost#options) for `frost` itself go before the script.
Every word after a script file or `-` is an argument for the script, even one that starts with `-`.

A script with a compile error does not run at all; a script with only warnings runs ([`lang.errors`]).
`frost` shows warnings only for the script it runs, not for the modules it imports.

A script named like a subcommand, such as a file named `check`, is taken as that subcommand; write `frost run check` to run the file.

A script file may begin with a `#!` line, which is a comment.
On Unix-like systems, an executable script file that begins this way runs as a command of its own.
Run as `./hello.frst Ada`, this one prints `hello, Ada`:

```frost illustrative
#!/usr/bin/env frost
print($'hello, ${args[1]}')
```

## The `args` Array

The script `frost` runs can read the name `args`, an Array of Strings that `frost` binds before the script runs ([how a host runs a script](frost:lang.overview#how-a-host-runs-a-script)).
Its first element names the script: the script file's path exactly as written, `'-e'` for code given with `-e`, or `'-'` for a script read from standard input.
The script's arguments follow:

| Command line | `args` |
|---|---|
| `frost greet.frst Ada` | `['greet.frst', 'Ada']` |
| `frost ./tools/greet.frst Ada Lin` | `['./tools/greet.frst', 'Ada', 'Lin']` |
| `frost -e 'print(args)' Ada` | `['-e', 'Ada']` |
| `frost - Ada` | `['-', 'Ada']` |
| `frost`, reading standard input | `['-']` |

An index out of range gives `null` ([array indexes](frost:lang.types.collections#array-indexes)), so `or` supplies a default for a missing argument:

```frost illustrative
def name = args[1] or 'world'   # the first argument, if there is one
print($'hello, ${name}')
```

`args` is bound only for the script `frost` runs: the modules it imports and the interactive session have none ([`lang.modules`]).

The option `--no-args` compiles the script with `args` unbound, as a host that binds no `args` would.
With [`frost check`](frost:host.frost#check), it checks a script meant for such a host.
A script that uses `args` is then a compile error, and no arguments may follow the script.

## Finding modules

`frost` serves file modules: a script can import another script file as a module ([`lang.modules`]).

`import('lib.strings')` loads the file `lib/strings.frst`.
A module name is a list of names separated by `.`: each name before the last is a directory, and the last is the file, with `.frst` added.
Each name starts with an ASCII letter or underscore, followed by any number of ASCII letters, digits, and underscores.
A module name of any other form, such as `my-module` or `./utils.frst`, names no file, and importing it raises an error.

Names under `std` and `ext` always load the [installed modules](frost:host.frost#installed-modules), never files ([what is importable](frost:lang.modules#what-is-importable)).

`frost` searches these module directories in order, and loads the first matching file it finds:

1. the directory of the script file or image it runs (with `-e` or `-`, there is none);
2. the working directory;
3. each directory in the environment variable `FROST_MODULE_PATH`, separated as in the platform's `PATH` (by `:` on Unix-like systems, `;` on Windows).

A directory that does not exist is skipped, and a relative directory in `FROST_MODULE_PATH` is relative to the working directory.

```sh
FROST_MODULE_PATH=$HOME/frost/lib:/usr/local/share/frost frost tools/report.frst
```

Here `import('dates')` looks for `tools/dates.frst`, then `dates.frst` in the working directory, then `$HOME/frost/lib/dates.frst`, then `/usr/local/share/frost/dates.frst`, and loads the first that exists.

A module's own imports search the same module directories, so the first is always the directory of the script `frost` runs, never the module's.
For example, in `pkg/outer.frst`, `import('inner')` looks for `inner.frst` in the module directories, not for `pkg/inner.frst`.
To load `pkg/inner.frst`, write `import('pkg.inner')`; it is found under whichever module directory holds `pkg`.

A module reached through symbolic links is the file they lead to, so two links to one file are one module.

`frost` runs each file module once, at its first import, and every later import of the same file receives the same exports.
If importing a module raised an error, its next import runs it again.

Write a module name in the same case as its file.
On a filesystem that ignores case, `Util` and `util` find the same file, and may load as one module or as two.

## Installed modules

These modules are built into `frost`, so every script can import them by name, as `import('std.math')`.

The standard library:
[`std.bits`], [`std.encoding`], [`std.fs`], [`std.math`], [`std.os`], [`std.random`], [`std.regex`], [`std.string`], and [`std.time`].

The extensions that come with Frost:
[`ext.argparse`], [`ext.datetime`], [`ext.formats`], [`ext.http`], [`ext.sqlite`], and [`ext.uuid`].

## Output and exit status

[`global@print`] writes to standard output, and [`std.os.stderr.writeln`] to standard error.
`frost` discards the script's value and its exports, so only what the script writes appears.
Compile errors, warnings, and runtime errors go to standard error.

### Uncaught errors

An error that nothing catches stops the script ([`lang.errors`]).
`frost` writes the error's message to standard error, then a trace of the calls in progress when it was raised, innermost first, and exits with status 1.
Whatever the script printed before the error stays printed.

### Ending with fatal

[`global@fatal`] ends the run at once.
What `frost` does with its argument depends on the argument:

- A String is written to standard error, and the exit status is 1.
- A Map whose only keys are `message` and `code`, both optional: `message`, a String, is written to standard error, and `code`, an Int from 1 to 255, is the exit status (1 if left out).
- Any other value, including a Map that breaks these rules, is written to standard error as the text [`global@debug_dump`] gives for it, and the exit status is 1.

A message is followed by a line break, unless it already ends with one.

```frost illustrative
# writes the usage line to standard error and exits with status 2
if len(args) != 3: fatal({message: 'usage: resize WIDTH HEIGHT', code: 2})
```

A `fatal` in an imported module raises an ordinary error at the import instead ([`global@fatal`]); left uncaught, it exits with status 1, as any other error does.

### Exit statuses

| Status | When |
|---|---|
| 0 | the script ran to its end, or a subcommand succeeded |
| 1 | the script did not compile, raised an error that nothing caught, or called `fatal` without a valid `code` |
| 2 | `frost` itself could not do its work (see below) |
| `fatal`'s `code` | the script called `fatal` with a valid `code` |

Status 2 means one of these:

- the command line is invalid;
- a script file or standard input cannot be read, or is not UTF-8 text;
- an image is given to a subcommand that takes only a script;
- an image cannot be loaded;
- a file `frost` was asked to write cannot be written.

A script can also exit with status 2 by giving it to `fatal` as its `code`, as the example above does.

## Options

These options apply to every form of `frost` and to every subcommand.
`frost --help` lists them, and `frost --version` prints the version of `frost`.

- `--color WHEN` sets when `frost` colors its diagnostics, listings, syntax trees, and interactive sessions.
  With `auto`, the default, it colors what goes to a terminal, unless the environment variable `NO_COLOR` has a value.
  With `always` or `never`, it always or never colors.
- `--ascii` draws diagnostics, syntax trees, and interactive sessions with ASCII characters only, instead of Unicode box drawing.
- `-O SETTINGS`, or `--optimize SETTINGS`, changes which optimizations the compiler applies.
  Optimizations change how fast a script runs and the bytecode [`frost list`](frost:host.frost#list-and-ast) shows, never what the script computes.
- `--no-args` compiles the script without [`args`](frost:host.frost#the-args-array).

Every optimization is on unless `-O` changes it.
`SETTINGS` is a list of settings separated by commas, applied from left to right:
`all` turns every optimization on, `none` turns every one off, and `NAME=true` or `NAME=false` turns on or off the optimization `NAME`.
In an interactive session, [`:optimize`](frost:host.frost#session-commands) lists the optimizations by name.
`preset=all` and `preset=none` are other spellings of `all` and `none`.
`-O` may be given more than once, and each applies after the ones before it.
For example, this shows the bytecode of a script compiled with only constant folding:

```sh
frost list -O none,constant-fold=true greet.frst
```

An image runs as it was compiled, whatever `-O` and `--no-args` say.

## Subcommands

A subcommand's name comes first, then its options and its script.
Wherever a subcommand takes a script, `-` names standard input.
`frost help check` lists the options of `check`, and likewise for each subcommand.

### check

`frost check greet.frst` compiles the script and writes its compile errors and warnings, without running it.
The exit status is 0 if the script compiles, and 1 if it does not.

The script is compiled with `args` bound, as for a run, unless `--no-args` is given.
A script written for another host may use names that host binds before the script runs.
`--scope` gives those names, separated by commas, so that the script compiles as it would there instead of reporting them as not defined:

```sh
frost check --scope request,config handler.frst
```

### compile

`frost compile greet.frst -o greet.img` compiles a script, without running it, to the image file that `-o` names.
`frost greet.img Ada`, or `frost run greet.img Ada`, runs the image without compiling it again; its `args` is `['greet.img', 'Ada']`, as for a script file.
Only the same version of Frost can run an image.
A damaged image may crash `frost`, so run only images you trust.

### run

`frost run` runs a script or an image, as `frost` alone does ([running a script](frost:host.frost#running-a-script)).
It is needed only for a file named like a subcommand, as in `frost run check`.

### repl

`frost repl` starts an [interactive session](frost:host.frost#interactive-sessions).

### list and ast

`frost list greet.frst` prints the bytecode a script compiles to, or that an image holds.
`frost ast greet.frst` prints the syntax tree a script parses to.
Both are for studying how Frost reads and compiles a script; their output may change from one version to the next.

### docs

`frost docs -o book` writes, into the directory `book`, the source of a book documenting the language, every module `frost` installs, and the `frost` command itself.
[mdBook](https://rust-lang.github.io/mdBook/), installed separately, builds it: `mdbook build book`.
Files of the same names in the directory are replaced; other files are left alone.

## Interactive sessions

`frost repl` starts an interactive session: you type Frost code, and `frost` runs it and shows its value.
`frost` with no arguments at a terminal does the same.

```text
~> def price = 4
~> price * 3
12
```

Each input runs as soon as it is complete.
A name an input binds with `def` or `defn` stays bound for the inputs after it, and a later input may bind the same name again.
A session can import the same modules as a script given with `-e` ([finding modules](frost:host.frost#finding-modules)).
The session ends at Ctrl-D on an empty line, at `:quit`, or when its input ends.

`frost` shows the value of each input, unless it is `null`.
A String value is shown quoted.
What an input prints appears as it would for a script.
A compile error or a runtime error is shown on standard error, and the session goes on; so does a `fatal`, which ends only that input.
A session shows no warnings.

The name `results` holds the values of the most recent inputs, oldest first, so `results[-1]` is the latest.
It keeps up to five unless the [configuration file](frost:host.frost#the-configuration-file) says otherwise, and only values that were shown: an input that fails, or whose value is `null`, adds none.
`results` is an ordinary name, so an input may bind it to something else.

### Input over several lines

An input continues onto the next line while a bracket or a multiline String is left open, or while a line ends with `:` or `->`.
At a terminal, each further line has its own prompt:

```text
~> defn total(prices) ->
..>      prices @ reduce(0, plus)
~> total([1, 2, 3])
6
```

### Session commands

A line that starts with `:` is a command to the session, not Frost code:

| Command | What it does |
|---|---|
| `:help` | lists the commands |
| `:quit` | ends the session |
| `:bindings` | lists the names bound so far, with the type of each value |
| `:globals` | lists the globals |
| `:undef NAME ...` | removes the bindings of the names given |
| `:reset` | starts the session over: removes every binding and recent result, and reads the configuration file again |
| `:disassemble CODE` | shows the bytecode `CODE` compiles to, without running it |
| `:ast CODE` | shows the syntax tree `CODE` parses to |
| `:optimize` | lists the optimizations, and whether each is on |
| `:optimize SETTINGS` | changes the optimizations for later inputs, as [`-O`](frost:host.frost#options) does |
| `:config reload` | reads the configuration file again |
| `:history` | lists the history, oldest first |
| `:clear-history` | forgets the history, and empties the history file |
| `:strings` | shows how String values are shown: `quoted` or `plain` |
| `:strings quoted`, `:strings plain` | shows String values quoted, or as plain text |

`:history`, `:clear-history`, and `:strings` work only in a session with line editing.
A command's name may be shortened to any start of it that begins no other command's name, as `:q` for `:quit`.

### Line editing and history

At a terminal, a session edits lines with the usual Emacs-style keys, or Vi-style keys if the configuration file asks for them.
Some keys worth knowing:

- Up and Down move through earlier inputs, and Ctrl-R searches them.
- Ctrl-C discards the input being typed, and stops an input that is running.
- Ctrl-D on an empty line ends the session.
- Ctrl-O opens the input being typed in the editor that the environment variable `VISUAL` or `EDITOR` names.

The history is kept from one session to the next, in this file:

| Platform | History file |
|---|---|
| Linux | `$XDG_STATE_HOME/frost/history`, or `~/.local/state/frost/history` |
| macOS | `~/Library/Application Support/frost/history` |
| Windows | `%LOCALAPPDATA%\frost\history` |

If that file cannot be read, the history lasts only for the session.

`frost repl --basic` reads plain lines, without line editing or history, even at a terminal.
A session does the same when its standard input or standard output is not a terminal, as when input is piped in.

### The configuration file

A session starts by reading its configuration file, if there is one:

| Platform | Configuration file |
|---|---|
| Linux | `$XDG_CONFIG_HOME/frost/repl.frst`, or `~/.config/frost/repl.frst` |
| macOS | `~/Library/Application Support/frost/repl.frst` |
| Windows | `%APPDATA%\frost\repl.frst` |

`frost repl --no-config` starts a session that reads no configuration file.

The configuration file is a Frost script, and its exports are the settings.
The export `session` is a Map of settings for the session, and `terminal` a Map of settings for line editing.
Any other export is ignored.

```frost illustrative
def repl = import('repl')

export def session = {results_kept: 10, preload: {str: 'std.string'}}

defn prompt(info) -> if info.failed: repl.colors.red('!> ') else: '~> '

export def terminal = {prompt, edit_mode: 'vi'}
```

`session` holds:

- `results_kept`: how many values `results` keeps, 5 by default.
  With 0, there is no `results`.
- `preload`: a Map from names to module names.
  As the session starts, and at each `:reset`, each name is bound to its module, as `def NAME = import(MODULE)` would bind it.

`terminal` holds:

- `prompt`: the prompt before the first line of each input, `~>` by default.
- `continuation_prompt`: the prompt before each further line, `..>` by default.
- `right_prompt`: text shown at the right of the first line, none by default.
- `edit_mode`: `'emacs'`, the default, or `'vi'`, for the keys lines are edited with.
- `strings`: `'quoted'`, the default, to show a String value quoted and escaped, or `'plain'`, to show its text as it is.
  Only a value that is itself a String is shown plain, not a String inside an Array or a Map.

Each of the three prompts is a String, or a function that takes a Map and returns a String.
The Map holds `number`, the number of the input in the session, from 1; `failed`, whether the input before it failed; and `cwd`, the working directory, or `null` if it cannot be read.
A prompt replaces the default entirely, colors included.
The `terminal` settings apply only in a session with line editing.

The configuration file runs apart from the session, so the names it binds are not bound in the session.
It may import only [`std.string`], [`std.math`], and `repl`, which helps color the prompts.
`repl.colors` holds a function for each of the terminal's 16 colors, which wraps a String in that color: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, and `white`, and each of these with `bright_` in front, as `bright_red`.
`repl.style` holds `bold`, `dim`, `italic`, and `underline`.
In a session without color, these functions return the String unchanged.
The file and its functions run under small limits, so a prompt function that runs away fails quickly.

`:config reload` reads the file again and applies `results_kept` and the `terminal` settings, but not `preload`.
`:reset` applies the `session` settings again, `preload` included.

A setting left out, or `null`, keeps its default.
A problem with the file is shown, and the session goes on without it:

- With no file, nothing is set.
- A file that cannot be read, does not compile, or raises an error sets nothing.
- An unknown setting, or a setting of the wrong type, makes its Map, `session` or `terminal`, set nothing; the other still applies.
- A prompt function that raises an error, or returns anything but a String, is reported, and the default prompt is used from then on.

When `:config reload` finds a problem that sets nothing, the settings stay as they were.
