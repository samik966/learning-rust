# 02 Types

**One line:** Rust numbers have a fixed size and sign, never mix implicitly, and convert only with an explicit `as`.

## JS you know
```ts
let rows: number = 1000000;   // one number type for everything
rows * 36.6;                  // int and float mix silently
const sep: string = ",";      // one char is still a string
const cell: [number, number] = [3, 5];
```

## Mind map
```mermaid
mindmap
  root((types))
    integers
      i8 i16 i32 i64 signed
      u8 u16 u32 u64 unsigned
      default i32
    floats
      f32 f64
      default f64
    other
      bool true false
      char single quotes
      tuple (u32, u32)
    pitfalls
      no int float mixing
      as truncates silently
      overflow is an error
```

## Simple explanation
Every number type names its sign (`i` or `u`) and its size in bits.
`9` is an integer and `9.0` is a float; they never mix without `as`.
`as` always succeeds: on a value that does not fit it wraps or truncates without warning.
`'a'` is a `char`; `"a"` is text (`&str`). Tuples group fixed values: `cell.0` or `let (r, c) = cell;`.
Analogy: JS has one big bucket; Rust has labelled jars, and pouring between jars needs `as`.

## Example
```rust
let rows: u32 = 1_000_000;            // counts: integer
let kb: f64 = rows as f64 * 0.25;     // convert only for the math
let delim: char = ',';
let cell: (u32, u32) = (3, 5);
let (row, col) = cell;

let x: i32 = 300;
let byte = x as u8;                   // 44, silently wrong
```

## Common errors
| Error message | Meaning | Fix |
|---------------|---------|-----|
| `cannot multiply `u32` by `f64`` | int and float mixed | `as f64` on the integer |
| `cannot multiply `f64` by `{integer}`` | literal `9` in float math | write `9.0` |
| `this arithmetic operation will overflow` | result does not fit the type | use a wider type (`u16`) |
| `literal out of range for `u8`` | constant does not fit | wider type, or fix the constant |
| `expected `char`, found `&str`` | used `","` for a char | single quotes: `','` |

## Rules of thumb
- Counts and indexes: unsigned integers. Measurements: `f64`.
- Pick `f32` only when memory matters for many stored values.
- Store the type that matches the meaning; cast only where the math needs it.
- Treat every `as` as a place where data can be lost.

## Related
- Exercise: [learn/p01-foundations/02-types](../learn/p01-foundations/02-types)
- Previous: [01 Immutability](01-immutability.md). Next: [03 Functions](03-functions.md)
