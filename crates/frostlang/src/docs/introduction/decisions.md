# Making decisions

A script often has to choose: free shipping or a fee, the customer's coupon or none.
In Frost you choose between values with an `if` expression, which tests a value's truthiness.
This page covers `if`, which values count as truthy, comparing values, the `and`, `or`, and `not` operators, and `do` blocks for a branch that needs several statements.

## Choosing with `if`

`if` is an expression: it gives a value, which you can bind with `def` like any other.
(Think C's ternary `?:` operator.)
Shipping is free on an order of 25 or more, and costs 5 otherwise:

```frost
def subtotal = 30
def shipping = if subtotal >= 25: 0 else: 5
shipping
#= {result: 0}
```

A colon follows the condition, and another follows `else`.
Each branch is a single expression.

Add choices with `elif`, as many as you need.
The conditions are tested in order, and the first one that holds picks its branch:

```frost
def subtotal = 12
def shipping = if subtotal >= 25: 0
    elif subtotal >= 10: 3
    else: 5
shipping
#= {result: 3}
```

Without an `else`, an `if` gives `null` when no condition holds:

```frost
def subtotal = 8
if subtotal >= 25: 'free shipping'
#= {result: null}
```

If you are used to braces after a condition, Frost rejects them:

```rejected-frost
def subtotal = 30
if subtotal >= 25 { 0 } else { 5 }
```

The error's help reads "`if` takes a colon after its condition".
Write the colon form instead:

```frost
def subtotal = 30
if subtotal >= 25: 0 else: 5
#= {result: 0}
```

An operator written after an `if` belongs to its last branch.
To add to the whole `if`, wrap it in parentheses:

```frost
def subtotal = 30
(if subtotal >= 25: 0 else: 5) + subtotal
#= {result: 30}
```

[`lang.expressions`] has every rule for `if`, including how it may be laid out across lines.

## Truthiness

`if` switches on truthiness, not only on Bools.
Every value is truthy, except for `false` and `null`.
Even `0`, `''`, `[]`, and `{}` are truthy:

```frost
[
    if 0: 'truthy' else: 'falsy',
    if '': 'truthy' else: 'falsy',
    if []: 'truthy' else: 'falsy',
    if {}: 'truthy' else: 'falsy',
    if false: 'truthy' else: 'falsy',
    if null: 'truthy' else: 'falsy',
]
#= {result: ['truthy', 'truthy', 'truthy', 'truthy', 'falsy', 'falsy']}
```

So a value that may be missing makes a fine condition.
Here the coupon is `null`, so the `if` takes its `else`:

```frost
def coupon = null
if coupon: $'coupon: ${coupon}' else: 'no coupon'
#= {result: 'no coupon'}
```

## Comparing values

The comparison operators are `==`, `!=`, `<`, `<=`, `>`, and `>=`, and each gives a Bool.
`<`, `<=`, `>`, and `>=` compare numbers, and also Strings, character by character:

```frost
[12 >= 10, 3 != 4, 'apple' < 'pear']
#= {result: [true, true, true]}
```

`==` never treats values of different types as equal, not even an Int and a Float: `3 == 3.0` is `false`.
`<` and `>` do compare an Int with a Float:

```frost
[3 == 3.0, 3 == 3, 3 < 3.5]
#= {result: [false, true, true]}
```

Comparisons do not chain.
To test that a value lies between two others, you might write this:

```rejected-frost
def qty = 5
1 < qty < 10
```

It is rejected with "comparison operators cannot chain or mix", and the message suggests joining the comparisons with `and`:

```frost
def qty = 5
1 < qty and qty < 10
#= {result: true}
```

[`lang.operators`] has the full rules for equality and ordering.

## The `and`, `or`, and `not` operators

`and` and `or` combine conditions.
They bind more loosely than comparisons, so no parentheses are needed:

```frost
def subtotal = 30
def coupon = null
subtotal >= 25 and not coupon
#= {result: true}
```

They do not always give a Bool, though: each gives one of its operands.
`a or b` gives `a` if it is truthy, and `b` otherwise.
`a and b` gives `a` if it is falsy, and `b` otherwise:

```frost
[null or 'none', 'HALF' or 'none', 42 and 'yes', null and 'yes']
#= {result: ['none', 'HALF', 'yes', null]}
```

Both short-circuit: when the left operand decides the result, the right one is not evaluated at all.

Since `or` gives its right operand when the left one is falsy, it is the way to give a default to a value that may be `null`.
A missing discount counts as no discount:

```frost
def subtotal = 30
def discount = null
subtotal - (discount or 0)
#= {result: 30}
```

The default replaces `false` too, since `false` is falsy.

`not` turns a truthy value into `false` and a falsy one into `true`.
Unlike `and` and `or`, it always gives a Bool:

```frost
[not null, not false, not 0, not 'HALF']
#= {result: [true, true, false, false]}
```

## Several statements with `do`

A branch of an `if` is one expression.
When a branch needs a few steps, write a `do` block.
`do { ... }` holds statements, separated by line breaks or `;`, and its value is its last expression.
Express delivery adds a rush fee to the base fee:

```frost
def subtotal = 18
def express = true
def shipping = if subtotal >= 25: 0
    else: do {
        def base = 5
        def rush = if express: 4 else: 0
        base + rush
    }
shipping
#= {result: 9}
```

A `do` block has its own scope: `base` and `rush` are bound only inside it, and are not defined after it.

Indentation makes no block in Frost.
Without `do`, a second indented line under a branch is a statement of its own, which runs whatever the condition.

Braces alone are not a block.
After the colon, `{` starts a Map (see [`lang.types.collections`]), so this is rejected:

```rejected-frost
def express = true
if express: { def rush = 4; rush } else: 0
```

The error's help reads "`{` starts a Map here; for a block of statements, use `do { ... }`".
The working form:

```frost
def express = true
if express: do { def rush = 4; rush } else: 0
#= {result: 4}
```

[`lang.expressions`] covers `do` blocks in full.

Next, [Arrays and Maps](frost:intro.collections) turns one order into a whole list of them.
