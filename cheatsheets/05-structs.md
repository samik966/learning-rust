# 05 Structs

**One line:** a `struct` holds the data and `impl` holds its functions. A function with `self` is a method; one without `self` is an associated function.

## JS you know
```ts
class Temperature {
  constructor(public celsius: number) {}
  static fromFahrenheit(f: number) { return new Temperature((f - 32) * 5 / 9); }
  fahrenheit() { return this.celsius * 9 / 5 + 32; }
}
```

## Mind map
```mermaid
mindmap
  root((struct))
    struct
      named fields with types
      all fields set at creation
      literal Rect { width, height }
    impl
      associated fn, no self
        Type::name()
        new is a convention
        many, any names
      method, has &self
        value.name()
        reads fields
    Self vs self
      Self is the type
      self is the value
    pitfalls
      mut is per binding, not per field
      no overloading, use new names
      no inheritance, no override
      println {r} needs Display
```

## Simple explanation
`struct` lists the fields. `impl` adds functions to that same type, and a type can have several `impl` blocks.
No `self` parameter means an associated function, called with `Type::name()`. It often builds a value (`new`, `from_x`) but does not have to.
A `&self` parameter means a method, called with `value.name()`. It reads the value it is called on.
`Self` is the type and `self` is the value. `let r` locks every field, and `let mut r` unlocks them all.
Analogy: a struct is a form with labelled boxes, and `impl` is the instruction sheet stapled to it.

## Example
```rust
struct Temperature { celsius: f64 }

impl Temperature {
    fn new(celsius: f64) -> Self { Self { celsius } }       // associated fn
    fn from_fahrenheit(f: f64) -> Self {                    // second constructor:
        Self::new((f - 32.0) * 5.0 / 9.0)                   // a new name, no overloading
    }
    fn fahrenheit(&self) -> f64 { self.celsius * 9.0 / 5.0 + 32.0 } // method
}

let t = Temperature::new(36.6);
let f = t.fahrenheit();                  // same as Temperature::fahrenheit(&t)
let lit = Temperature { celsius: 0.0 };  // literal works too
```

## Common errors
| Error message | Meaning | Fix |
|---------------|---------|-----|
| `cannot assign to `r.width`, as `r` is not declared as mutable` | binding is immutable, so every field is | `let mut r`, or shadow `let mut r = r;` |
| `duplicate definitions with name `new`` | tried to overload | use a different name: `from_x` |
| ``Rect` doesn't implement `std::fmt::Display`` | `{r}` on a struct | print the fields; traits come in Phase 2 |
| `missing field `height` in initializer` | literal without every field | set every field |

## Rules of thumb
- Read-only methods take `&self`. `&mut self` and `self` come in steps 9 and 10.
- Give each constructor a name that says how it builds: `new`, `from_fahrenheit`, `square`.
- Reuse `Self::new` inside other functions instead of repeating the fields.
- Keep `mut` as narrow as possible, with shadowing if needed.

## Related
- Exercise: [learn/p01-foundations/05-structs](../learn/p01-foundations/05-structs)
- Previous: [04 Control flow](04-control-flow.md). Next: 06 enums and match
