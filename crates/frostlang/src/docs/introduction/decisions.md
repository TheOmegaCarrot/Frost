# Making decisions

A script often has to choose: free shipping or a fee, the customer's coupon or none.
In Frost you choose between values with an `if` expression, which tests whether a value is truthy (explained below).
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

Add more choices with `elif`, as many as you need.
Frost tests the conditions in order.
The first condition that is met picks its branch:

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

Many languages put a branch in braces.
Frost uses the colons instead, so this is rejected:

```rejected-frost
def subtotal = 30
if subtotal >= 25 { 0 } else { 5 }
```

The last branch of an `if` reaches as far right as it can.
So an operator written after an `if` becomes part of its last branch.
To use the value of the whole `if`, wrap it in parentheses.
In the first element below, `+ subtotal` is part of the `else` branch, which is not taken.
In the second, it adds to the value of the whole `if`:

```frost
def subtotal = 30
[
    if subtotal >= 25: 0 else: 5 + subtotal,
    (if subtotal >= 25: 0 else: 5) + subtotal,
]
#= {result: [0, 30]}
```

[`lang.expressions`] has every rule for `if`, including how it may be laid out across lines.

## Truthiness

`if` switches on truthiness, not only on Bools.
Every value is truthy, except for `false` and `null`.
Even `0`, `''`, `[]`, and `{}` are truthy.
Below, only the last two tests take their `else`:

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

So you can use a value that may be missing as a condition.
Here the coupon is `null`, so the `if` takes its `else`:

```frost
def coupon = null
if coupon: $'coupon: ${coupon}' else: 'no coupon'
#= {result: 'no coupon'}
```

## Comparing values

The comparison operators are `==`, `!=`, `<`, `<=`, `>`, and `>=`, and each gives a Bool.
`<`, `<=`, `>`, and `>=` put values in order.
They work on numbers, Strings, Bytes, and Arrays.
Other types have no order.
Strings compare character by character.
Each of these comparisons is true:

```frost
[12 >= 10, 3 != 4, 'apple' < 'pear']
#= {result: [true, true, true]}
```

Values of different types are never equal by `==`, not even an Int and a Float.
But `<`, `<=`, `>`, and `>=` do compare an Int with a Float.
Here `3 == 3.0` is `false`, while `3 == 3` and `3 < 3.5` are both `true`:

```frost
[3 == 3.0, 3 == 3, 3 < 3.5]
#= {result: [false, true, true]}
```

Comparisons do not chain.
To test that a value is between two others, you might write this, as in math:

```rejected-frost
def qty = 5
1 < qty < 10
```

Frost rejects it.
Join the two comparisons with `and` instead:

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
subtotal >= 25 and coupon == null
#= {result: true}
```

They do not always give a Bool, though: each gives one of its operands.
`a or b` gives `a` if it is truthy, and `b` otherwise.
`a and b` gives `a` if it is falsy, and `b` otherwise:

```frost
def coupon = 'HALF'
[null or 'none', coupon or 'none', 42 and 'yes', null and 'yes']
#= {result: ['none', 'HALF', 'yes', null]}
```

Both short-circuit: if the left operand decides the result, Frost does not evaluate the right one.

Since `or` gives its right operand when the left one is falsy, it is a handy way to supply a default for a value that may be `null`.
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
[not null, not false, not 0, not '']
#= {result: [true, true, false, false]}
```

## Several statements with `do`

A branch of an `if` is one expression.
When a branch needs a few steps, write a `do` block.
`do { ... }` holds definitions and expressions, separated by line breaks or `;`.
Its value is the value of its last expression.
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

Indentation does not make a block in Frost.
A line that starts with `elif` or `else` continues the `if` because of its keyword, not its indentation.
Without `do`, a second statement indented under a branch is separate from the `if`.
It runs no matter what the condition is.
Here `express` is `false`, so `rush` is `null`, but the `print` still runs:

```frost
def express = false
def rush = if express: 4
    print('adding a rush fee')

rush
#= {result: null, printed: ['adding a rush fee']}
```

Braces alone do not make a block either.
After the colon, `{` starts a Map (see [`lang.types.collections`]).
A Map cannot hold a `def`, so this is rejected:

```rejected-frost
def express = true
if express: { def rush = 4; rush } else: 0
```

Write `do` before the brace:

```frost
def express = true
if express: do { def rush = 4; rush } else: 0
#= {result: 4}
```

[`lang.expressions`] covers `do` blocks in full.

Next, [Arrays and Maps](frost:intro.collections) shows how to work with a whole list of orders instead of one.
