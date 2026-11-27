# Welcome to Frost

This is the start of a short tour of Frost, for anyone about to write a first script.
This page says what Frost is and how to run it, gives a first taste of the code, and explains how to read the examples.
It ends with a map of the rest of the tour.

## What Frost is

Frost is a small, dynamically typed, functional scripting language.
Its values are immutable: once made, a value never changes.
There are no loops and no classes.
Instead, data flows through functions: each function takes a value and builds a new one from it.

Frost is made to be embedded in other programs.
A program that runs Frost scripts is called a host.
The host decides what a script can do, such as whether it can read files.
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

When a script ends with an expression, that expression's value is the script's value.
When `frost` runs a script, it does not show that value.
So a script run this way shows its results by printing them.
Here is `hello.frst`, followed by comments that show what running it does:

```frost
print('hello, world')
#= {result: null, printed: ['hello, world']}
```

It prints `hello, world`.
The comments also show the script's value, `null`, which `frost` does not show.
"Reading the examples", below, explains these comments.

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
[`global@map`] applies [`global@to_upper`] to each word that is left.
[`global@join`] puts the words back together.
These functions are globals: every script can use them without importing anything.
The threading operator, `@`, passes the value on its left to the call on its right, as the first argument.
So the words flow from one step to the next.
Inside the parentheses, a line break does not end the expression, so each step can have its own line.
The fox and the dog have only three letters each, so they do not make the cut.

Do not worry about the details yet: each piece has its own page later in the tour.

## Reading the examples

Comments start with `#` and run to the end of the line (see [`lang.lexical`]):

```frost
# Frost ignores this line.
1 + 2 # and the rest of this one
#= {result: 3}
```

This script ends with `1 + 2`, so its value is `3`.

Most examples end with comments that show what running them does:

- `# =>` shows the script's value.
- `# prints:` shows what the script prints with [`global@print`]. There is one such comment for each call to `print`, in order.
- `# => error mentioning` shows part of the message of an error the script raises.

For example, this script prints a line, and its value is `12`:

```frost
def price = 4
print('pricing')
price * 3
#= {result: 12, printed: ['pricing']}
```

This one raises an error, because it divides by zero:

```frost
def total = 10
total / 0
#= {raises: 'by zero'}
```

A few examples end without these comments.
Some work with files or command-line arguments, so their result depends on where they run.
Others show code that Frost rejects, often a habit from another language.
The text beside each of these says that Frost rejects it, and shows what to write instead.

## The rest of the tour

The tour follows one running example, a small shop's orders, built up one page at a time:

- [Values and names](frost:intro.basics): the simple values, `def`, arithmetic, Strings, and printing.
- [Making decisions](frost:intro.decisions): `if`, truthiness, comparisons, and `and` and `or`.
- [Arrays and Maps](frost:intro.collections): the two collections, and building updated copies of them.
- [Functions](frost:intro.functions): lambdas, `defn`, recursion, and functions as values.
- [Working through collections](frost:intro.iteration): `map`, `filter`, `reduce`, and threading with `@`.
- [Pattern matching](frost:intro.matching): `match`, and branching on the shape of a value.
- [When things go wrong](frost:intro.errors): errors, raising them, and catching them.
- [Modules and the standard library](frost:intro.modules): `import`, `export`, and the `std` modules.

After the tour, the reference describes the whole language, one topic per page.
It starts at [`lang.overview`].
Each global, such as [`global@map`], also has its own entry that describes everything it does.

Start the tour with [Values and names](frost:intro.basics).
