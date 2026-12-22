# 01 Immutability

**One line:** In Rust every binding is immutable unless you write `mut`; shadowing reuses a name for a new binding.

## JS you know
```ts
let count = 0; count = 1;     // mutable by default
const limit = 100;            // locked binding...
const arr = []; arr.push(1);  // ...but contents still change
```

## Mind map
```mermaid
mindmap
  root((let))
    let
      immutable binding and contents
      compile-time check
    let mut
      value changes many times
      counters, totals, loop accumulators
    shadowing
      new binding, same name
      may change type
      clean a value once, then lock it
    pitfalls
      shadow inside a block dies at the closing brace
      shadow inside if or for does not change the outer name
```

## Simple explanation
`let` binds a name to a value and locks both the name and the contents.
`let mut` allows the value to change; readers see `mut` and know to watch it.
Shadowing (`let x = ...` again) makes a new binding; the old value is hidden, not changed.
A shadow lives only until the end of its `{ }` block.
Analogy: `let` is pen, `let mut` is pencil, shadowing is a new pen line below the old one.

## Example
```rust
let mut total = 10;      // changes over time: mut
total += 5;

let input = "  hi  ";
let input = input.trim(); // cleaned once: shadow, stays immutable

let n = "42";
let n: i32 = n.parse().unwrap(); // shadow may change type; mut cannot
```

## Common errors
| Error message | Meaning | Fix |
|---------------|---------|-----|
| `cannot assign twice to immutable variable` | assigned to a `let` without `mut` | add `mut`, or shadow if it changes once |
| `mismatched types` after `x = ...` on a `let mut` | `mut` keeps the type fixed | shadow with `let x = ...` instead |
| warning: `variable does not need to be mutable` | `mut` never used | remove `mut` |

## Rules of thumb
- Start with `let`; add `mut` only when the compiler asks.
- Changes many times, or inside a loop or `if`: `let mut`.
- Transformed once, then fixed: shadow.
- Never shadow inside a block to update an outer variable: it compiles and is wrong.

## Related
- Exercise: [learn/p01-foundations/01-immutability](../learn/p01-foundations/01-immutability)
- Next: 02 types
