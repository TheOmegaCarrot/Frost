# OS

The `std.os` module connects a script to the world outside it: environment variables, the process and the system it runs on, the clock, other programs, and the standard input, output, and error streams.

```frost illustrative
def os = import('std.os')
```

A host decides which modules a script may import, and may leave this one out.

## Environment

These functions and values describe the process running the script and the system it runs on.

### `getenv`

Reads an environment variable.

```frost illustrative
os.getenv(name)
```

Returns the variable's value as a String, or `null` if the variable is not set.
A variable whose value is not valid UTF-8 also reads as `null`, as does a name no variable can have, such as `''` or one containing `=`.
On Windows, case does not matter in a name: `os.getenv('PATH')` reads the variable that [`env`] lists as `Path`.

`or` gives a fallback for a variable that is not set:

```frost illustrative
def editor = os.getenv('EDITOR') or 'vi'
```

### `env`

Returns every environment variable as a Map.

```frost illustrative
os.env()
```

The keys are the variables' names, with their case as the environment has it (on Windows, `PATH` may be listed as `Path`).
The values are Strings.
A variable that [`getenv`] cannot read is left out, such as one whose value is not valid UTF-8.

The names of every variable that starts with `MYAPP_`:

```frost illustrative
os.env() @ keys() @ filter(fn name -> name @ starts_with('MYAPP_'))
```

### `pid`

Returns the ID of the process running the script, as an Int.

```frost illustrative
os.pid()
```

### `platform`

A String naming the operating system the script runs on, such as `'linux'`, `'macos'`, or `'windows'`.

```frost illustrative
os.platform
```

The names are those of Rust's [`std::env::consts::OS`](https://doc.rust-lang.org/std/env/consts/constant.OS.html), which lists them all.
Where Frost runs without an operating system, as in some WebAssembly builds, `os.platform` is `null`.

The separator between the directories listed in `PATH` differs by system:

```frost illustrative
def path_separator = if os.platform == 'windows': ';' else: ':'
```

### `arch`

A String naming the processor architecture the script runs on, such as `'x86_64'` or `'aarch64'`.

```frost illustrative
os.arch
```

The names are those of Rust's [`std::env::consts::ARCH`](https://doc.rust-lang.org/std/env/consts/constant.ARCH.html), which lists them all.

## Time

These functions read the clock and pause the script.
They count time in Int microseconds, as [`std.time`] does; its functions convert to and from other units.

### `now`

Returns the current time, as Int microseconds since the Unix epoch (midnight UTC at the start of January 1, 1970).

```frost illustrative
os.now()
```

The time comes from the system clock, which can be set forward or back, so a later reading can be smaller than an earlier one.
To measure how long something takes, use [`monotonic`].
On a system with no clock, `os.now()` returns `null`.

### `monotonic`

Returns a reading of a clock that never decreases, as Int microseconds.

```frost illustrative
os.monotonic()
```

The readings count from an unspecified starting point, so a single reading means nothing on its own.
The difference between two readings is the time that passed between them, even if the system clock is changed in between.
On a system with no clock, `os.monotonic()` returns `null`.

Timing a step, with [`std.time.as_seconds`] to show the result in seconds:

```frost illustrative
def time = import('std.time')

def start = os.monotonic()
build_report()
def elapsed = os.monotonic() - start

time.as_seconds(elapsed)   # 0.25, for example
```

### `sleep`

Pauses the script for a number of microseconds, then returns `null`.

```frost illustrative
os.sleep(microseconds)
```

Raises an error if `microseconds` is negative or not an Int.

[`std.time.seconds`] turns a number of seconds into microseconds:

```frost illustrative
def time = import('std.time')

os.sleep(time.seconds(2))
```

## Running programs

### `run`

Runs another program, waits for it to finish, and returns its output and how it ended.

```frost illustrative
os.run(program, arguments)
os.run(program, arguments, options)
```

`program` is a String: the name of a program found on the system's search path (the `PATH` environment variable), or a path to one.
The search uses the program's own `PATH`, so an `env` or `replace_env` option that sets `PATH` changes which program is found.
`arguments` is an Array of Strings, each passed to the program as one whole argument.
No shell is involved, so spaces, quotes, and wildcards in an argument have no special meaning:

```frost illustrative
os.run('ls', ['-l', 'My Documents'])
```

To use a shell's features, run the shell:

```frost illustrative
os.run('sh', ['-c', 'ls *.txt | wc -l'])
```

`os.run` returns a Map with these entries:

| Key | Value |
|---|---|
| `stdout` | everything the program wrote to its standard output, as a String |
| `stderr` | everything the program wrote to its standard error, as a String |
| `exit_code` | the program's exit code, as an Int, or `null` if a signal ended it |
| `signal` | the number of the signal that ended the program, as an Int, or `null` if it exited |

Signals exist only on Unix-like systems; elsewhere `signal` is always `null`.
A non-zero exit code is not an error: check `exit_code` to see whether the program succeeded.

```frost illustrative
def result = os.run('git', ['status', '--short'])

if result.exit_code == 0: result.stdout
else: error(result.stderr)
```

`os.run` holds the program's whole output in memory, so it is not suited to a program that writes a very large amount of output.

By default, the program uses the same environment variables and working directory as the process running the script, and its standard input is empty.
`options` can change each of these.
It is a Map that may hold any of these entries:

| Key | Value |
|---|---|
| `stdin` | a String or Bytes, sent to the program's standard input |
| `cwd` | a String: the directory to run the program in |
| `env` | a Map of Strings to Strings: variables to add to the environment, replacing any of the same name |
| `replace_env` | a Map of Strings to Strings: the program's whole environment, in place of the script's |
| `binary` | a Bool: `true` returns `stdout` and `stderr` as Bytes instead of Strings (default `false`) |

```frost illustrative
os.run('sort', [], {stdin: 'pear\napple\nfig\n'}).stdout   # 'apple\nfig\npear\n'
```

```frost illustrative
os.run('make', ['test'], {cwd: 'project', env: {VERBOSE: '1'}})
```

Raises an error if the program cannot be started (for example, if it is not found), or if `cwd` is not an existing directory.
Also raises an error if `options` holds an unknown key, a value of the wrong type, or both `env` and `replace_env`.
A `null` value is an error too, whether as an entry's value or as `options` itself: leave it out to use the default.
Also raises an error if the program's standard output or standard error is not valid UTF-8, unless `binary` is `true`.

## Standard streams

`os.stdin`, `os.stdout`, and `os.stderr` are the standard input, output, and error streams of the process running the script.
Each is a Map of functions, called as `os.stdout.writeln('done')`.
They work as the same functions do on the files that [`std.fs`] opens, whose entries document them in full.
Reading or writing raises an error if the system reports a failure, such as writing to a pipe whose reader has exited.

### `stdin`

The standard input stream, a Map of functions that read it.

```frost illustrative
os.stdin
```

It has the reading functions of a [`std.fs.reader`], but not `tell`, `seek`, `close`, or `is_open`.
A read waits until input arrives or the stream ends.
From a terminal, input arrives a line at a time, when the user presses Enter.

### `stdin.eof`

Tests whether standard input has ended, as [`std.fs.reader.eof`] does for a file.

```frost illustrative
os.stdin.eof()
```

If no input is waiting, it waits until some arrives or the stream ends.

### `stdin.read_line`

Reads the next line of standard input, as [`std.fs.reader.read_line`] does for a file.

```frost illustrative
os.stdin.read_line()
```

A prompt, then the answer:

```frost illustrative
os.stdout.write('Name: ')
os.stdout.flush()

def name = os.stdin.read_line()
os.stdout.writeln($'Hello, ${name}!')
```

To read all of standard input at once, use [`stdin.read_rest`].

### `stdin.read_one`

Reads the next character of standard input, as [`std.fs.reader.read_one`] does for a file.

```frost illustrative
os.stdin.read_one()
```

### `stdin.read_bytes`

Reads up to `count` octets of standard input, as [`std.fs.reader.read_bytes`] does for a file.

```frost illustrative
os.stdin.read_bytes(count)
```

It waits until `count` octets have arrived or the input ends.

### `stdin.read_rest`

Reads the rest of standard input, until it ends, as [`std.fs.reader.read_rest`] does for a file.

```frost illustrative
os.stdin.read_rest()
```

### `stdin.read_rest_bytes`

Reads the rest of standard input, until it ends, as [`std.fs.reader.read_rest_bytes`] does for a file.

```frost illustrative
os.stdin.read_rest_bytes()
```

### `stdout`

The standard output stream, a Map of functions that write to it.

```frost illustrative
os.stdout
```

It has the `write`, `writeln`, and `flush` of a [`std.fs.writer`].
Output may be held back; [`stdout.flush`] sends it at once.
[`global@print`] may not write to standard output, since the host decides where its output goes; `os.stdout` always does.

### `stdout.write`

Writes a String or Bytes to standard output, as [`std.fs.writer.write`] does to a file.

```frost illustrative
os.stdout.write(text)
```

### `stdout.writeln`

Writes a String or Bytes and then a line ending to standard output, as [`std.fs.writer.writeln`] does to a file.

```frost illustrative
os.stdout.writeln(text)
```

### `stdout.flush`

Sends any output held back, and returns `null`.

```frost illustrative
os.stdout.flush()
```

Call it after writing a prompt that does not end its line, so the prompt shows before the script waits for input.

### `stderr`

The standard error stream, a Map of functions that write to it.

```frost illustrative
os.stderr
```

It has the `write`, `writeln`, and `flush` of a [`std.fs.writer`].
It is for error messages and diagnostics, kept apart from a script's regular output.

### `stderr.write`

Writes a String or Bytes to standard error, as [`std.fs.writer.write`] does to a file.

```frost illustrative
os.stderr.write(text)
```

### `stderr.writeln`

Writes a String or Bytes and then a line ending to standard error, as [`std.fs.writer.writeln`] does to a file.

```frost illustrative
os.stderr.writeln(text)
```

```frost illustrative
os.stderr.writeln('warning: no input files')
```

### `stderr.flush`

Sends any output held back, and returns `null`.

```frost illustrative
os.stderr.flush()
```
