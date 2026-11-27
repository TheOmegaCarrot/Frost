# Welcome to Frost

This page starts a short tour of Frost for someone about to write a first script.
It covers what the language is, how to run it, a first taste of real code, how to read the examples, and the route the rest of the tour takes.

## What Frost is

Frost is a small, dynamically typed, functional scripting language.
Its values are immutable: once made, a value never changes.
There are no loops and no classes.
Instead, data flows through functions, each building a new value from the last.

Frost is made to be embedded.
A host application runs a script and decides what it may reach, such as whether it may read files.
The `frost` command is one host, and the one this tour uses.
[`lang.overview`] describes how a host runs a script.

## Running Frost

The `frost` command runs a script from a file, or code you give it with `-e`:

```sh
frost hello.frst
frost -e "print('hello, world')"
```

`frost repl` starts an interactive session, where you type code and see each value as you go.
Running `frost` with no arguments at a terminal does the same.

When `frost` runs a script, it discards the script's value, so a script run this way shows its results by printing them.
Here is all of `hello.frst`:

```frost
print('hello, world')
#= {result: null, printed: ['hello, world']}
```

The `#=` line at its end records what running it gives; "Reading the examples" below explains it.

## A first taste

This script takes a sentence, keeps its long words, and shouts them:

```frost
def sentence = 'the quick brown fox jumps over the lazy dog'
(
    split(sentence, ' ')
    @ filter(fn w -> len(w) > 3)
    @ map(to_upper)
    @ join(', ')
)
#= {result: 'QUICK, BROWN, JUMPS, OVER, LAZY'}
```

[`global@split`] breaks the sentence into words.
[`global@filter`] keeps the words that pass a test: here, that their [`global@len`] is over 3.
[`global@map`] applies [`global@to_upper`] to each word that is left, and [`global@join`] puts them back together.
The threading operator, `@`, hands the value on its left to the call on its right, so the words flow from one step to the next.
The fox and the dog, at three letters each, do not make the cut.

Do not worry about the details yet: each piece has its own page later in the tour.

## Reading the examples

Comments start with `#` and run to the end of the line (see [`lang.lexical`]):

```frost
# Frost ignores this line.
1 + 2 # and the rest of this one
#= {result: 3}
```

When a script ends with an expression, the script's value is that expression's value: here, `1 + 2`, which is `3`.
The `#=` lines at the end of an example start with `#`, so they are comments to Frost itself.
They show what running the example gives, as a Map:

- `result` is the script's value;
- `printed` lists the lines it prints with [`global@print`], in order;
- `raises` is part of the message of the error it raises.

Every such example is run as part of the documentation's check, so each one does what its `#=` lines say:

```frost
def price = 4
print('pricing')
price * 3
#= {result: 12, printed: ['pricing']}
```

```frost
def total = 10
total / 0
#= {raises: 'Division by zero'}
```

A few examples have no `#=` lines.
Some need files or the `frost` command, so they are shown but not run.
Others show a habit from another language that Frost rejects, each beside the form that works.

## The route

The tour builds up a small shop's orders, one page at a time:

- [Values and names](frost:intro.basics): the simple values, `def`, arithmetic, Strings, and printing.
- [Making decisions](frost:intro.decisions): `if`, truthiness, comparisons, and `and` and `or`.
- [Arrays and Maps](frost:intro.collections): the two collections, and building changed copies of them.
- [Functions](frost:intro.functions): lambdas, `defn`, recursion, and functions as values.
- [Working through collections](frost:intro.iteration): `map`, `filter`, `reduce`, and threading with `@`.
- [Pattern matching](frost:intro.matching): `match`, and branching on the shape of a value.
- [When things go wrong](frost:intro.errors): errors, raising them, and catching them.
- [Modules and the standard library](frost:intro.modules): `import`, `export`, and the `std` modules.

After the tour, the reference covers the whole language exactly, one topic per page, starting at [`lang.overview`].
Each global, such as [`global@map`], has its own entry with its full behavior.

Start the tour with [Values and names](frost:intro.basics).
