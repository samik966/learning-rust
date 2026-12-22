# 04 Control flow

**One line:** `if` and `loop` are expressions that produce values, conditions must be real `bool`s, and `for` walks a range.

## JS you know
```ts
const abs = n >= 0 ? n : -n;                 // ternary for a value
for (let i = 1; i <= 10; i++) { total += i; }
while (count) { count--; }                   // 0 is falsy
while (true) { if (done) break; }
```

## Mind map
```mermaid
mindmap
  root((control flow))
    if
      is an expression
      branches same type
      no ternary needed
      no else gives ()
    loops
      for i in range
      while bool
      loop until break
      break value
    ranges
      a..b excludes b
      a..=b includes b
    pitfalls
      no truthiness
      no parens, braces required
      no i++, use += 1
```

## Simple explanation
`if` is an expression: each branch is a block, and the chosen block's last expression is the value. Both branches must have the same type, so a ternary is not needed.
Conditions must be `bool`. Rust never treats `0` or `""` as false, so you write `count > 0`.
`for i in a..b` walks a range. `..` excludes the end and `..=` includes it.
`loop` repeats until `break`, and `break value;` makes the loop produce that value.
Analogy: a Rust `if` is a vending machine. Every slot must give the same kind of snack.

## Example
```rust
let abs = if n >= 0 { n } else { -n };   // value from if

let mut sum = 0;
for i in 1..=10 {                        // 1 to 10 inclusive
    if i % 2 == 0 { sum += i; }          // statement: ends with ;
}

let mut power = 1;
let first_big = loop {
    if power >= 1000 { break power; }    // loop gives 1024
    power *= 2;
};

while countdown > 0 { countdown -= 1; }  // bool condition
```

## Common errors
| Error message | Meaning | Fix |
|---------------|---------|-----|
| `mismatched types: expected `bool`, found integer` | number used as a condition | compare: `n > 0` |
| `if` and `else` have incompatible types | branches give different types | make both branches the same type |
| `if` may be missing an `else` clause | `if` used as a value without `else` | add `else` |
| `manual implementation of .is_multiple_of()` (clippy) | `n % 3 == 0` has a method form | fine for now; methods come in step 5 |

## Rules of thumb
- Use the `if` expression when both branches give a value. Otherwise use an `if` statement.
- Prefer `for` over a range to `while` with a counter.
- Use `loop` with `break value` to search for something, in place of `while (true)`.
- Check `..` vs `..=` every time: off-by-one errors live there.

## Related
- Exercise: [learn/p01-foundations/04-control-flow](../learn/p01-foundations/04-control-flow)
- Previous: [03 Functions](03-functions.md). Next: [05 Structs](05-structs.md)
