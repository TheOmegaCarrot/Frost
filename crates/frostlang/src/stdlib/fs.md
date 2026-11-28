# Fs

The `std.fs` module works with files and directories: reading and writing files, taking paths apart, finding files, and copying, moving, and removing them.

```frost illustrative
def fs = import('std.fs')
```

A path is a String, such as `'notes/today.txt'`.
A relative path is relative to the working directory of the host that runs the script; [`cwd`] gives that directory, and a script cannot change it.
A function that returns paths raises an error if a path it would return, such as a file name found on disk, is not valid UTF-8.

A function raises an error when the operating system refuses the operation, for example when a file does not exist or the host lacks permission to read it.
A script that can import this module can read and change any file its host can.

## Paths

These functions build paths and take them apart.
A path's components are the names between its `/` separators: `'/home/ana/notes.txt'` has the components `home`, `ana`, and `notes.txt`.
Only [`absolute`], [`canonical`], and [`cwd`] look at the file system; the others work on the text of a path alone.

### `concat`

Joins two paths.

```frost illustrative
fs.concat(base, path)
```

`concat` returns `path` placed under `base`, with a separator between them where one is needed.
If `path` is absolute, it replaces `base`.

```frost
fs.concat('/home/ana', 'notes/today.txt')
#= {result: '/home/ana/notes/today.txt'}
```

```frost
fs.concat('/home/ana', '/etc/hosts')
#= {result: '/etc/hosts'}
```

### `filename`

Returns the last component of a path.

```frost illustrative
fs.filename(path)
```

A trailing `/` is ignored.
`filename` returns the empty String if the path ends in `..` or has no last component, such as `'/'`.

```frost
[fs.filename('/home/ana/notes.txt'), fs.filename('/home/ana/'), fs.filename('/')]
#= {result: ['notes.txt', 'ana', '']}
```

### `stem`

Returns the last component of a path without its extension.

```frost illustrative
fs.stem(path)
```

Only the last extension is removed.
A filename whose only `.` is its first character, such as `'.bashrc'`, has no extension; its stem is the whole filename.
The stem followed by the [`extension`] gives back the [`filename`].

```frost
[fs.stem('/home/ana/notes.txt'), fs.stem('archive.tar.gz'), fs.stem('.bashrc')]
#= {result: ['notes', 'archive.tar', '.bashrc']}
```

### `extension`

Returns the extension of a path's last component, with its leading `.`.

```frost illustrative
fs.extension(path)
```

Only the last extension is returned.
It is the empty String if the filename has no extension, including a filename whose only `.` is its first character, such as `'.bashrc'`.

```frost
[fs.extension('/home/ana/notes.txt'), fs.extension('archive.tar.gz'), fs.extension('README'), fs.extension('.bashrc')]
#= {result: ['.txt', '.gz', '', '']}
```

### `parent`

Returns a path without its last component.

```frost illustrative
fs.parent(path)
```

A trailing `/` is ignored.
`parent` returns the empty String if the path has no parent, such as `'notes.txt'` or `'/'`.

```frost
[fs.parent('/home/ana/notes.txt'), fs.parent('/home/ana/'), fs.parent('/home'), fs.parent('notes.txt')]
#= {result: ['/home/ana', '/home', '/', '']}
```

### `absolute`

Returns the absolute form of a path.

```frost illustrative
fs.absolute(path)
```

A relative path is placed under the working directory, which [`cwd`] gives.
The path need not exist.
A `.` component is dropped.
Neither symlinks nor `..` are resolved against the file system; to resolve both, use [`canonical`].
`absolute` raises an error if `path` is empty.

```frost illustrative
fs.absolute('notes.txt')   # '/home/ana/notes.txt', with /home/ana as the working directory
```

### `canonical`

Returns the absolute path of an existing file, with every symlink, `.`, and `..` resolved.

```frost illustrative
fs.canonical(path)
```

`canonical` raises an error if nothing exists at `path`, including when `path` is a symlink to nothing.

```frost illustrative
fs.canonical('./notes/../notes.txt')   # '/home/ana/notes.txt', with /home/ana as the working directory, holding a notes directory
```

### `cwd`

Returns the working directory of the host running the script.

```frost illustrative
fs.cwd()
```

## File types and information

These functions say what is at a path.
The `is_*` functions return `false` when nothing is at the path.
[`exists`] and the `is_*` functions also return `false` when the host cannot look at the path, such as a file inside a directory it may not read.

### `exists`

Tests whether anything, such as a file or a directory, exists at a path.

```frost illustrative
fs.exists(path)
```

A symlink is followed, so `exists` returns `false` for a symlink to nothing; [`is_symlink`] returns `true` for it.

### `is_file`

Tests whether a path is a regular file, following a symlink.

```frost illustrative
fs.is_file(path)
```

### `is_directory`

Tests whether a path is a directory, following a symlink.

```frost illustrative
fs.is_directory(path)
```

### `is_symlink`

Tests whether a path is a symlink, even one to nothing.

```frost illustrative
fs.is_symlink(path)
```

The symlink itself is checked, not what it points to.

### `is_block`

Tests whether a path is a block device, following a symlink.

```frost illustrative
fs.is_block(path)
```

It is always `false` except on Unix.

### `is_character`

Tests whether a path is a character device, such as `/dev/null`, following a symlink.

```frost illustrative
fs.is_character(path)
```

It is always `false` except on Unix.

### `is_fifo`

Tests whether a path is a named pipe (a FIFO), following a symlink.

```frost illustrative
fs.is_fifo(path)
```

It is always `false` except on Unix.

### `is_socket`

Tests whether a path is a Unix domain socket, following a symlink.

```frost illustrative
fs.is_socket(path)
```

It is always `false` except on Unix.

### `stat`

Returns a Map describing the file at a path.

```frost illustrative
fs.stat(path)
```

`stat` describes a symlink itself, not what it points to.
The Map always has every key below; a value the system does not know is `null`.

| Key | Value |
|---|---|
| `type` | The kind of file: `'regular'`, `'directory'`, `'symlink'`, `'block'`, `'character'`, `'fifo'`, `'socket'`, or `'unknown'` |
| `perms` | The permissions: a Map with the keys `owner`, `group`, and `others`, each holding a Map from `read`, `write`, and `exec` to a Bool, as in `info.perms.owner.write` |
| `size` | The size in octets; for a symlink, the length of the path it holds |
| `modified` | When the file was last changed, as an Int count of microseconds since the Unix epoch (1970-01-01 UTC), the same form as [`std.os.now`] |
| `created` | When the file was created, in the same form, or `null` where the file system does not record it |
| `uid` | The ID of the user who owns the file |
| `gid` | The ID of the file's group |
| `inode` | The file's inode number |
| `device` | The ID of the device holding the file |
| `links` | The number of hard links to the file |

On Unix, two paths name the same file when their `inode` and `device` are both equal.

`stat` raises an error if nothing exists at `path`.

```frost illustrative
def info = fs.stat('notes.txt')
[info.type, info.size, info.perms.owner.write]   # ['regular', 1024, true]
```

### `size`

Returns the size of a regular file in octets, following a symlink.

```frost illustrative
fs.size(path)
```

`size` raises an error if nothing exists at `path`, or if `path` is a directory or anything else that is not a regular file.
[`stat`] gives a size for any kind of file.

### `read_link`

Returns where a symlink points, exactly as the symlink holds it.

```frost illustrative
fs.read_link(path)
```

`read_link` follows one symlink only: if the symlink points to another symlink, it returns the second one's path.
A relative target stays relative to the symlink's directory.
The target need not exist.
A path that is not a symlink is returned as it is.
`read_link` raises an error if nothing exists at `path`.

```frost illustrative
fs.symlink('notes.txt', 'latest')
fs.read_link('latest')   # 'notes.txt'
```

## Finding files

These functions list what a directory holds, or find the paths that match a pattern.

### `list`

Returns the paths of everything in a directory, sorted.

```frost illustrative
fs.list(path)
```

Each path in the result is `path` joined with a name from the directory, so a relative directory gives relative paths.
The result includes names that start with a `.`, and does not include `.` or `..`.
`list` raises an error if `path` is not a directory, or cannot be read.

```frost illustrative
fs.list('photos')   # ['photos/beach.jpg', 'photos/old', 'photos/snow.jpg']
```

To list only some files, filter the result with [`global@filter`], or use [`glob`]:

```frost illustrative
fs.list('photos') @ filter($(fs.extension($) == '.jpg'))
```

### `list_recursively`

Returns the paths of everything inside a directory, at any depth, sorted.

```frost illustrative
fs.list_recursively(path)
```

The result includes every file and directory below `path`, but not `path` itself.
A directory comes just before what it holds.
A symlink to a directory is listed but not entered.
An unreadable subdirectory is listed but not entered.
`list_recursively` raises an error if `path` is not a directory, or cannot be read.

```frost illustrative
fs.list_recursively('site')   # ['site/css', 'site/css/main.css', 'site/index.html']
```

### `glob`

Returns the paths that match a pattern with wildcards, sorted.

```frost illustrative
fs.glob(pattern)
fs.glob(pattern, options)
```

A pattern is a path in which some components hold wildcards:

| Wildcard | Matches |
|---|---|
| `*` | Any run of characters within one component, including none |
| `?` | Any one character |
| `[abc]` | Any one of the characters listed |
| `[a-z]` | Any one character in the range |
| `[!abc]` | Any one character not listed |
| `**` | Any number of directories, including none; it must be a whole component, as in `src/**/*.rs` |

A pattern ending in `**` matches everything below.
A pattern ending in `/` matches only directories.
A component without wildcards is used exactly as written, and a pattern with no wildcards at all returns its path if anything is there, even a symlink to nothing.
To match a wildcard character itself, put it in brackets: `[*]` matches `*`.

Each matching path appears once.
A relative pattern gives relative paths, and an absolute pattern gives absolute paths.
A directory that does not exist or cannot be read matches nothing, without raising an error.

By default, a wildcard does not match a file or directory whose name starts with `.`, and `**` does not enter such a directory.
A pattern that spells out the leading `.`, such as `.*` or `.config/*`, still matches them.
`**` does not enter a symlink to a directory, though `*` and components written out do.

`options` is a Map with these keys, each optional:

- `hidden`: a Bool; `true` lets wildcards match names starting with `.`. It is `false` by default.
- `case_sensitive`: a Bool; `false` lets an ASCII letter in a component with wildcards match either case. It is `true` by default.

`glob` raises an error if the pattern is not valid, or if `options` has an unknown key or a value that is not a Bool.

```frost illustrative
fs.glob('src/**/*.rs')   # ['src/lib.rs', 'src/parse/lexer.rs']
fs.glob('*.JPG', {case_sensitive: false})   # ['beach.jpg', 'snow.JPG']
fs.glob('*/')   # every directory in the working directory
```

An unclosed `[` makes a pattern invalid:

```frost
fs.glob('notes/[a')
#= {raises: 'invalid pattern'}
```

## Reading and writing

[`read`], [`write`], and [`append`] read or write a whole file in one call.
To read a file a piece at a time, or write one over time, open a stream with [`open_read`], [`open_write`], or [`open_append`].

### `read`

Reads a whole file as a String.

```frost illustrative
fs.read(path)
```

`read` raises an error if the file does not exist or cannot be read, or if its content is not valid UTF-8; [`read_bytes`] reads any file.

```frost illustrative
fs.read('notes.txt') @ lines()
```

### `read_bytes`

Reads a whole file as Bytes.

```frost illustrative
fs.read_bytes(path)
```

`read_bytes` raises an error if the file does not exist or cannot be read.

### `write`

Writes a String or Bytes to a file, replacing what it held.

```frost illustrative
fs.write(path, text)
```

`write` creates the file if it does not exist, and returns `null`.
Raises an error if the file cannot be written, such as when its directory does not exist.

```frost illustrative
fs.write('notes.txt', 'Buy milk\n')
```

### `append`

Adds a String or Bytes to the end of a file.

```frost illustrative
fs.append(path, text)
```

`append` creates the file if it does not exist, and returns `null`.
Raises an error if the file cannot be written, such as when its directory does not exist.

```frost illustrative
fs.append('log.txt', 'started\n')
```

### `open_read`

Opens a file for reading, returning a `reader` stream.

```frost illustrative
fs.open_read(path)
```

The reader starts at the beginning of the file.
`open_read` raises an error if the file does not exist or cannot be opened.

```frost illustrative
def input = fs.open_read('data.csv')
def header = input.read_line()
def rest = input.read_rest()
input.close()
```

### `open_write`

Opens a file for writing, returning a `writer` stream.

```frost illustrative
fs.open_write(path)
```

`open_write` empties the file if it exists, and creates it if it does not.
Raises an error if the file cannot be opened, such as when its directory does not exist.

```frost illustrative
def out = fs.open_write('report.txt')
out.writeln('Report')
out.writeln('======')
out.close()
```

### `open_append`

Opens a file for adding to its end, returning a `writer` stream.

```frost illustrative
fs.open_append(path)
```

`open_append` keeps what the file holds, and creates it if it does not exist.
Every write goes to the end of the file.
Raises an error if the file cannot be opened, such as when its directory does not exist.

```frost illustrative
def log = fs.open_append('log.txt')
log.writeln('started')
log.close()
```

## Changing files and directories

These functions create, copy, move, link, and remove files and directories.

### `mkdir`

Creates a directory, and any missing directories above it.

```frost illustrative
fs.mkdir(path)
```

`mkdir` returns `true` if it created the directory, and `false` if a directory was already there.
Raises an error if something other than a directory is in the way, at `path` or above it.

```frost illustrative
fs.mkdir('build/cache')   # true the first time, false after
```

### `copy`

Copies a file, or a directory and everything in it.

```frost illustrative
fs.copy(source, destination)
```

A file is copied to a new file at `destination`.
A directory is copied with everything it holds.
If a directory is already at `destination`, what `source` holds is copied into it, alongside what it already holds: `fs.copy('site', 'backup')` copies `site/index.html` to `backup/index.html`.

`copy` never replaces anything.
If anything is already in the way, it raises an error before copying anything.
Other failures, such as a file that cannot be read, may leave part of the copy behind.
Copying a file onto an existing directory raises an error; name the file's new path in full instead, as in `fs.copy('notes.txt', 'backup/notes.txt')`.

If `source` is a symlink, what it points to is copied; a symlink inside a copied directory is copied as a symlink.
`copy` returns `null`.

```frost illustrative
fs.copy('notes.txt', 'notes-backup.txt')
fs.copy('site', 'site-backup')
```

### `move`

Moves or renames a file or directory.

```frost illustrative
fs.move(source, destination)
```

If `source` is a file, a file already at `destination` is replaced.
`source` is never moved into a directory at `destination`: moving a file onto a directory raises an error.
To move a file into a directory, name its new path in full, as in `fs.move('notes.txt', 'archive/notes.txt')`.

`move` raises an error if `source` and `destination` are on different file systems (such as two disks); use [`copy`] then [`remove_recursively`] instead.
Also raises an error if `source` does not exist or cannot be moved.
`move` returns `null`.

```frost illustrative
fs.move('draft.txt', 'final.txt')
```

### `symlink`

Creates a symlink at `link` pointing to `target`.

```frost illustrative
fs.symlink(target, link)
```

`target` is stored as written: a relative target is relative to the symlink's directory, and it need not exist.
`symlink` returns `null`, and raises an error if anything is already at `link`.

```frost illustrative
fs.symlink('releases/v2', 'current')
```

### `remove`

Removes a file, a symlink, or an empty directory.

```frost illustrative
fs.remove(path)
```

`remove` returns `true` if it removed something, and `false` if nothing was at `path`.
Removing a symlink removes the link, not what it points to.
`remove` raises an error if `path` is a directory that is not empty; [`remove_recursively`] removes it.

```frost illustrative
fs.remove('notes-backup.txt')   # true, then false once it is gone
```

### `remove_recursively`

Removes a file or a directory and everything in it, returning how many files and directories it removed.

```frost illustrative
fs.remove_recursively(path)
```

The count includes `path` itself and every file, directory, and symlink inside it.
It is `0` if nothing was at `path`.
A symlink is removed, never followed, so nothing outside `path` is removed.

```frost illustrative
fs.remove_recursively('build')   # 12, for example; 0 once it is gone
```

## `reader` {.type}

A stream reading a file, which [`open_read`] returns.

A reader is a Map of functions sharing one open file and a current position; each read moves the position forward.
Call its functions with field access, as `input.read_line()`.
`read_line`, `read_one`, and `read_rest` return Strings, and raise an error on content that is not valid UTF-8; `read_bytes` and `read_rest_bytes` return Bytes.
Positions count octets from the start of the file.
Once the reader is closed, every function but `close` and `is_open` raises an error.
Standard input, in [`std.os`], and the in-memory readers of [`std.string.reader`] have the same reading functions.

### `reader.read_line`

Reads the next line, without its line ending.

```frost illustrative
reader.read_line()
```

A line ends at `\n` or `\r\n`; a `\r` alone does not end one.
`read_line` returns `null` once there is nothing left to read.
A `\n` at the very end of the file does not start an extra empty line.

```frost illustrative
def input = fs.open_read('names.txt')   # the file holds 'Ana\nBo\n'
[input.read_line(), input.read_line(), input.read_line()]   # ['Ana', 'Bo', null]
```

### `reader.read_one`

Reads the next character (one Unicode code point), as a String.

```frost illustrative
reader.read_one()
```

`read_one` returns `null` once there is nothing left to read.

### `reader.read_rest`

Reads everything left, as a String.

```frost illustrative
reader.read_rest()
```

`read_rest` returns the empty String once there is nothing left to read.

### `reader.read_bytes`

Reads up to `count` octets, as Bytes.

```frost illustrative
reader.read_bytes(count)
```

`read_bytes` returns fewer than `count` octets when fewer are left, and `null` once there is nothing left to read.
A `count` of `0` always returns empty Bytes, even when nothing is left.
Raises an error if `count` is negative.

### `reader.read_rest_bytes`

Reads everything left, as Bytes.

```frost illustrative
reader.read_rest_bytes()
```

`read_rest_bytes` returns empty Bytes once there is nothing left to read.

### `reader.eof`

Tests whether there is nothing left to read.

```frost illustrative
reader.eof()
```

### `reader.tell`

Returns the reader's position.

```frost illustrative
reader.tell()
```

### `reader.seek`

Moves the reader to `position`.

```frost illustrative
reader.seek(position)
```

`seek(0)` goes back to the start.
A position past the end is allowed; reading there finds nothing.
`seek` returns `null`, and raises an error if `position` is negative.

### `reader.close`

Closes the reader.

```frost illustrative
reader.close()
```

Closing a closed reader does nothing.
`close` returns `null`.

### `reader.is_open`

Tests whether the reader is still open.

```frost illustrative
reader.is_open()
```

## `writer` {.type}

A stream writing a file, which [`open_write`] and [`open_append`] return.

A writer is a Map of functions sharing one open file.
Call its functions with field access, as `out.writeln('done')`.
Positions count octets from the start of the file.
A writer from [`open_append`] has no `tell` or `seek`, since every write goes to the end of the file.
Standard output and standard error, in [`std.os`], and the in-memory writers of [`std.string.writer`] also have `write` and `writeln`.

Writes are buffered, so the file may not show them until `flush` or `close`.
Close a writer when done with it: closing writes out everything left, and raises an error if that fails.
Once the writer is closed, every function but `close` and `is_open` raises an error.

### `writer.write`

Writes a String or Bytes.

```frost illustrative
writer.write(text)
```

`write` returns `null`.

### `writer.writeln`

Writes a String or Bytes, then a line ending, `\n`.

```frost illustrative
writer.writeln(text)
```

`writeln` returns `null`.

### `writer.flush`

Writes out to the file everything written so far.

```frost illustrative
writer.flush()
```

`flush` returns `null`, and raises an error if writing out fails.

### `writer.tell`

Returns the writer's position.

```frost illustrative
writer.tell()
```

### `writer.seek`

Moves the writer to `position`, where the next write goes.

```frost illustrative
writer.seek(position)
```

A write after a seek writes over what is there.
A write past the end of the file fills the gap with octets of value `0`.
`seek` returns `null`, and raises an error if `position` is negative.

```frost illustrative
def out = fs.open_write('greeting.txt')
out.write('hello')
out.seek(0)
out.write('J')
out.close()
fs.read('greeting.txt')   # 'Jello'
```

### `writer.close`

Writes out everything left, then closes the writer.

```frost illustrative
writer.close()
```

`close` raises an error if writing out fails, such as when the disk is full; the writer is closed even so.
Closing a closed writer does nothing.
`close` returns `null`.

### `writer.is_open`

Tests whether the writer is still open.

```frost illustrative
writer.is_open()
```
