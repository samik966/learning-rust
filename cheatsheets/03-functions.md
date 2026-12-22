# 03 Functions

**One line:** a function body is a block, and a block gives back its last expression, unless a `;` turns that expression into a statement.

## JS you know
```ts
function cToF(c: number): number { return c * 9 / 5 + 32; }
const double = (n: number) => n * 2;     // implicit return
function log(msg: string): void { console.log(msg); }
```

## Mind map
```mermaid
mindmap
  root((functions))
    signature
      fn snake_case
      param types required
      -> return type
      no arrow means ()
    body
      last expression is returned
      ; makes a statement
      return for early exit
    blocks
      let y = { ... }
      last expression is the value
    pitfalls
      trailing ; returns ()
      expected i32 found ()
      inline {f(x)} not allowed in println
```

## Simple explanation
The signature must name every parameter type and the return type; `let` inside is still inferred.
The last expression without `;` is the return value. With `;` the value is dropped and the body gives `()`.
`()` is the unit type: an empty tuple, a real value with only one possible value. It plays the role of `void`.
Any `{ }` block works the same way, so `let y = { ... };` takes the block's last expression.
Analogy: a conveyor belt ships whatever sits at its end; a `;` bins the item and ships an empty box.

## Example
```rust
fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0                 // returned: no `;`
}

fn rect_stats(w: f64, h: f64) -> (f64, f64) {
    (w * h, 2.0 * (w + h))               // several values via a tuple
}

fn print_temp(c: f64) {                  // no `->`: returns ()
    println!("{c} C = {} F", c_to_f(c)); // expression goes after the comma
}

let (area, perimeter) = rect_stats(3.0, 4.0);
let fifty = { let x = 7; x * x + 1 };
```

## Common errors
| Error message | Meaning | Fix |
|---------------|---------|-----|
| `mismatched types: expected `i32`, found `()`` | body ends with `;`, so it returns `()` | remove the last `;` |
| `invalid format string` | wrote `{f(x)}` inside `println!` | `println!("{}", f(x))` |
| `function `cToF` should have a snake case name` (warning) | camelCase name | rename to `c_to_f` |

## Rules of thumb
- End a function with a bare expression; keep `return` for early exits.
- Define functions at top level; nest only a small helper used by one function.
- Return several values as a tuple and destructure it at the call site.
- `{name}` in `println!` takes only a variable name; put expressions after the comma.

## Related
- Exercise: [learn/p01-foundations/03-functions](../learn/p01-foundations/03-functions)
- Previous: [02 Types](02-types.md). Next: [04 Control flow](04-control-flow.md)
