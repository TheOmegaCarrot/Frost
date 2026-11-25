# Pattern matching

How `match` picks an arm.

## Arms

Arms are tried in order; the first that matches wins.

```frost
match 2 {
    1 => 'one',
    2 => 'two',
    _ => 'many',
}
#= {result: "two"}
```

### Guards

A guard is written `if:`, as in [`match`](frost:/language/match).

```frost illustrative
match n {
    x if: x > 0 => 'positive',
    _ => 'other',
}
```
