# Sqlite

The `ext.sqlite` module works with SQLite databases: it opens a database, in a file or in memory, runs SQL on it, and reads the rows back as Maps.
It is an extension, which a host installs; the `frost` command installs every first-party extension.

```frost illustrative
def sqlite = import('ext.sqlite')
```

Opening a database gives a connection, a [`db`].
Here [`open_memory`] opens a database in memory, [`db.exec`] runs statements on it, and [`db.query`] returns a statement's rows:

```frost
def db = sqlite.open_memory()

db.exec('CREATE TABLE users (name TEXT, age INTEGER)')
db.exec('INSERT INTO users VALUES (?, ?)', ['Ana', 34])
db.exec('INSERT INTO users VALUES (?, ?)', ['Bo', 27])

db.query('SELECT name FROM users WHERE age > ?', [30])
#= {result: [{name: 'Ana'}]}
```

The SQL is SQLite's own, which [SQLite's documentation](https://www.sqlite.org/lang.html) describes.

## Opening a database

Each of these functions opens a new connection, a [`db`], and returns it.
Every connection they open enforces [foreign key constraints](https://www.sqlite.org/foreignkeys.html).
A script that can import this module can open, read, and change any database file its host can.

### `open`

Opens the database in a file for reading and writing, creating the file if it does not exist.

```frost illustrative
sqlite.open(path)
```

A relative `path` is relative to the working directory of the host that runs the script.
`path` may also be a `file:` URI, as [SQLite's URIs](https://www.sqlite.org/uri.html) describe, or one of SQLite's special names.
`':memory:'` opens a new database in memory, as [`open_memory`] does.
`''` opens a new, private, temporary database on disk.
An empty file opens as an empty database.

Raises an error if the database cannot be opened, such as when its directory does not exist.
Also raises an error if the file is not a SQLite database.

```frost illustrative
def db = sqlite.open('notes.db')

db.exec('CREATE TABLE IF NOT EXISTS notes (body TEXT)')
db.exec('INSERT INTO notes VALUES (?)', ['buy milk'])
```

### `open_readonly`

Opens an existing database in a file for reading only.

```frost illustrative
sqlite.open_readonly(path)
```

`path` is as for [`open`], but the file must already exist.
Raises an error if it does not, or if `path` is a URI asking for write access, such as `'file:notes.db?mode=rw'`.
On the connection it returns, every statement that writes to the database raises an error.

```frost illustrative
def db = sqlite.open_readonly('notes.db')

db.query('SELECT body FROM notes')
```

### `open_memory`

Opens a new, empty database held in memory.

```frost illustrative
sqlite.open_memory()
```

The database belongs to its connection alone, and is gone once the connection closes.
Each call opens a separate database:

```frost
def first = sqlite.open_memory()
def second = sqlite.open_memory()

first.exec('CREATE TABLE notes (body TEXT)')
second.query('SELECT * FROM notes')
#= {raises: 'no such table'}
```

## `version`

The version of the SQLite library in use, a String such as `'3.53.2'`.

```frost illustrative
sqlite.version
```

## `db` {.type}

A connection to a database: a Map of functions that run SQL on it.

[`open`], [`open_readonly`], and [`open_memory`] return one.
Call its functions with field access, as `db.query('SELECT 1')`.
A function raises an error when SQLite reports one, such as a constraint failing or a table not existing.
A host may also give a script a connection of its own, which may have only some of these functions.

[`db.exec`], [`db.query`], and [`db.reduce`] each run one SQL statement: their `sql` must hold exactly one, which a semicolon may end.
[`db.script`] runs several.
Outside a transaction, each statement's changes are committed as it ends.

Transactions come only from [`db.transaction`].
A transaction statement, such as `BEGIN`, `COMMIT`, or `SAVEPOINT`, raises an error in every function, [`db.script`] included.

### Bindings

A statement's parameters, such as `?` or `:id`, take their values from `bindings`, an Array or a Map:

- An Array gives the values in order, one for each parameter.
  A numbered parameter, such as `?2`, takes the element at that position, counting from 1, so the Array needs an element for each number up to the highest.
- For a Map, each named parameter (`:id`, `@id`, or `$id`) takes the value at the key `id`.
  Every parameter must have a key, and every key must name a parameter.
  A Map cannot bind a parameter without a name, such as `?` or `?2`.

Without `bindings`, a statement that has parameters raises an error.
Bind values rather than writing them into the SQL text: a bound value is always data, never SQL.

A name may appear more than once in a statement, and one key gives every appearance its value:

```frost
def db = sqlite.open_memory()

db.query('SELECT :word AS word, upper(:word) AS shout', {word: 'hi'})
#= {result: [{word: 'hi', shout: 'HI'}]}
```

Each value binds as a SQLite value of its type:

| Frost value | SQLite value |
|---|---|
| Null | NULL |
| Bool | INTEGER, `1` for `true` and `0` for `false` |
| Int | INTEGER |
| Float | REAL |
| String | TEXT |
| Bytes | BLOB |

An infinity (a [`type@std.math.SpecialFloat`]) binds as REAL.
Any other value, such as NaN, an Array, or a Map, raises an error.

### Rows

A row is a Map from each column's name to its value.
A column with no name of its own is keyed by its text, so `SELECT count(*)` gives a row keyed by `'count(*)'`.
SQLite does not promise that this name stays the same across its versions, so name such a column with `AS`.
When columns share a name, the row holds the value of the last such column.

Each value reads back as a Frost value of its SQLite type:

| SQLite value | Frost value |
|---|---|
| NULL | Null |
| INTEGER | Int |
| REAL | Float, or a [`type@std.math.SpecialFloat`] if infinite |
| TEXT | String |
| BLOB | Bytes |

SQLite has no Bool type, so a stored Bool reads back as `1` or `0`.
A column's declared type may also convert a value as it is stored, as [SQLite's type affinity](https://www.sqlite.org/datatype3.html) describes.
Here the INTEGER column `count` stores `'42'` as `42`, while `done` declares no type, so `true` stays `1`:

```frost
def db = sqlite.open_memory()

db.exec('CREATE TABLE t (count INTEGER, done)')
db.exec('INSERT INTO t VALUES (?, ?)', ['42', true])
db.query('SELECT count, done FROM t')
#= {result: [{count: 42, done: 1}]}
```

Reading TEXT that is not valid UTF-8 raises an error.

### `db.exec`

Runs one SQL statement and returns how many rows it changed.

```frost illustrative
db.exec(sql)
db.exec(sql, bindings)
```

The count is of the rows an `INSERT`, `UPDATE`, or `DELETE` changes, leaving out rows changed by triggers or foreign key actions.
Dropping a table that other tables' foreign keys reference first deletes its rows, and these count too.
Any other statement returns `0`.
A statement that returns rows still runs in full, and its rows are discarded.

The `UPDATE` here changes only the two items with a `count` above `0`:

```frost
def db = sqlite.open_memory()

db.exec('CREATE TABLE stock (item TEXT, count INTEGER)')
db.exec("INSERT INTO stock VALUES ('pens', 3), ('ink', 0), ('paper', 5)")
db.exec('UPDATE stock SET count = count - 1 WHERE count > ?', [0])
#= {result: 2}
```

### `db.query`

Runs one SQL statement and returns its rows, as an Array of Maps.

```frost illustrative
db.query(sql)
db.query(sql, bindings)
```

A statement that returns no rows gives `[]`.
`query` also runs a statement that changes rows; with a `RETURNING` clause, it returns the changed rows.
For a large result, [`db.reduce`] handles one row at a time instead.

```frost
def db = sqlite.open_memory()

db.exec('CREATE TABLE users (name TEXT, age INTEGER)')
db.exec("INSERT INTO users VALUES ('Ana', 34), ('Bo', 27), ('Cy', 41)")

db.query('SELECT name FROM users WHERE age > :min ORDER BY name', {min: 30})
#= {result: [{name: 'Ana'}, {name: 'Cy'}]}
```

### `db.reduce`

Runs one SQL statement and combines its rows into one value, by calling a function on each in turn.

```frost illustrative
db.reduce(sql, initial, function)
db.reduce(sql, bindings, initial, function)
```

The number of arguments tells the two forms apart: with three, the second is always `initial`, even if it is an Array or a Map.

`reduce` calls `function(accumulator, row)` for each row, with `initial` as the first accumulator and each call's result as the next, as [`global@reduce`] does for an Array.
It returns the last call's result, or `initial` if there are no rows.

```frost
def db = sqlite.open_memory()

db.exec('CREATE TABLE orders (customer TEXT, total INTEGER)')
db.exec("INSERT INTO orders VALUES ('ana', 30), ('bo', 12), ('ana', 5)")

db.reduce(
    'SELECT total FROM orders WHERE customer = ?',
    ['ana'],
    0,
    fn (sum, row) -> sum + row.total,
)
#= {result: 35}
```

A statement that only reads passes each row to `function` as it reads it, so the rows need not all fit in memory.
A statement that changes rows and returns them, with a `RETURNING` clause, runs in full before `function` takes the first row.

`function` may use the connection, but not close it.
If `function` changes the rows being read, whether later rows show the change is unspecified.
An error from `function` ends the statement, and `reduce` raises it.

### `db.script`

Runs several SQL statements, separated by semicolons, and returns how many rows they changed in all.

```frost illustrative
db.script(sql)
```

Unlike [`db.exec`], `script` counts the rows changed by triggers and foreign key actions too.
Outside a transaction, each statement is committed as it ends, so when one raises an error, the changes of those before it stay.

```frost
def db = sqlite.open_memory()

db.script('''
    CREATE TABLE colors (name TEXT);
    INSERT INTO colors VALUES ('red'), ('green');
    INSERT INTO colors VALUES ('blue');
    ''')
#= {result: 3}
```

### `db.last_insert_rowid`

Returns the [rowid](https://www.sqlite.org/lang_createtable.html#rowid) of the row last inserted on the connection, or `0` if none has been.

```frost illustrative
db.last_insert_rowid()
```

Inserts through any of the connection's functions count, those made in a transaction included, even one that is rolled back.
In a table with an `INTEGER PRIMARY KEY` column, that column holds the rowid.

```frost
def db = sqlite.open_memory()

db.exec('CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT)')
db.exec("INSERT INTO notes (body) VALUES ('first'), ('second')")
db.last_insert_rowid()
#= {result: 2}
```

### `db.transaction`

Calls a function in a transaction, so that its changes are all made, or none are.

```frost illustrative
db.transaction(function)
```

`transaction` begins a transaction and calls `function(tx)`, where [`tx`] runs SQL within it.
While the transaction is open, every function of `db` raises an error; use `tx` instead.
Once `function` returns, the transaction is committed.
If `function` raises an error, or the commit fails, the transaction is rolled back: every change made in it is undone.

`transaction` returns a Map, as [`global@try_call`] does:

- On success, `{ok: true, value: count}`, where `count` is how many rows changed in the transaction, counted as [`db.script`] counts them, rows an inner transaction undid included.
  The value `function` returns is discarded.
- On failure, `{ok: false, error: ..., trace: ...}`, where `error` is the error's payload, and `trace` is an Array of Strings naming the functions on the call stack when it was raised.

A failed transaction raises no error, so check `ok`.

The second transfer here would leave `ana` with a negative balance, so the `CHECK` fails, and both of its updates are undone:

```frost
def db = sqlite.open_memory()

db.exec('CREATE TABLE accounts (name TEXT, balance INTEGER CHECK (balance >= 0))')
db.exec("INSERT INTO accounts VALUES ('ana', 100), ('bo', 0)")

defn transfer(amount) -> db.transaction(fn tx -> {
    tx.exec("UPDATE accounts SET balance = balance + ? WHERE name = 'bo'", [amount])
    tx.exec("UPDATE accounts SET balance = balance - ? WHERE name = 'ana'", [amount])
})

def done = transfer(30)
def refused = transfer(500)

[done, refused.ok, db.query('SELECT balance FROM accounts ORDER BY name')]
#= {result: [{ok: true, value: 2}, false, [{balance: 70}, {balance: 30}]]}
```

The transaction takes the database's write lock as it begins.
Until it ends, a write from another connection waits for the lock, and raises an error if the lock is not freed in time.
That connection's [`PRAGMA busy_timeout`](https://www.sqlite.org/pragma.html#pragma_busy_timeout) sets how long it waits.
A transaction waits for the lock in the same way; if it cannot take the lock in time, `transaction` returns a failure without calling `function`.

If an error's payload holds a Function, or an Opaque that may hold one, the result's `error` is instead a String describing that error.

### `db.close`

Closes the connection.

```frost illustrative
db.close()
```

`close` returns `null`.
After it, calling any function of the connection raises an error, even `close`.
Raises an error if the connection is in use, as from within the function given to [`db.reduce`] or [`db.transaction`].

A connection also closes on its own once nothing refers to it or to any of its functions.

```frost
def db = sqlite.open_memory()

db.close()
db.query('SELECT 1')
#= {raises: 'closed'}
```

## `tx` {.type}

A transaction in progress: a connection whose functions run SQL within the transaction.

[`db.transaction`] passes one to its function.
A `tx` has all the functions of [`db`] except `close`: `exec`, `query`, `reduce`, `script`, `last_insert_rowid`, and `transaction`.
Each works as it does on `db`, but within the transaction, so its statements see the transaction's changes before they are committed.

`tx.transaction(function)` begins an inner transaction, a savepoint within the open one, and returns as [`db.transaction`] does.
If the inner transaction fails, only its own changes are undone, and the outer one goes on.
If the inner transaction succeeds, its changes join the outer one, and are undone if the outer one fails.

```frost
def db = sqlite.open_memory()

db.exec('CREATE TABLE log (entry TEXT)')

db.transaction(fn tx -> {
    tx.exec("INSERT INTO log VALUES ('kept')")
    tx.transaction(fn inner -> {
        inner.exec("INSERT INTO log VALUES ('undone')")
        error('give up')
    })
})

db.query('SELECT entry FROM log')
#= {result: [{entry: 'kept'}]}
```

A `tx` works only while its transaction is open and has no inner transaction open; while an inner one is open, use the inner one's `tx`.
Using a `tx` at any other time raises an error.

If SQLite rolls back the whole transaction, as an `OR ROLLBACK` conflict clause does, every nested transaction ends with it.
From then on, each `tx` raises an error, and each `transaction` call still running returns a failure once its function returns.
