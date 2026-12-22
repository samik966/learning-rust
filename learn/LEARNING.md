# Learning log

One entry per session. Newest at the bottom.

## Template
### YYYY-MM-DD: Phase N, step N: topic
- **Learned:**
- **Mistakes:**
- **Open questions:**

---


### 2026-12-14: Phase 1, step 1: immutable by default
- **Learned:** `let` is immutable (binding and contents); `let mut` opts in to change; shadowing makes a new binding with the same name and can change the type.
- **Mistakes:** Described shadowing as changing the value "in place"; it creates a new binding and hides the old one.
- **Open questions:** Blocks, loops and `if` were used before being taught; JS block-scope intuition carried over (covered in step 4).

### 2026-12-14: Phase 1, step 2: typed integers, floats, bool, char, tuples
- **Learned:** integer sizes and signs; `i32`/`f64` defaults; no implicit int/float mixing; `as` casts; overflow is caught at compile time when visible; `char` vs `&str`; tuples via `.0` and destructuring.
- **Mistakes:** Thought `as` fails on out-of-range values; it silently wraps or truncates on runtime values (`300_i32 as u8` is 44). Used `f32` where `f64` was asked.
- **Open questions:** A literal cast (`300 as u8`) is rejected by `overflowing_literals`, but a variable cast is not. Checked conversions come later.

### 2026-12-14: Side topic: toolchain and editor setup
- **Learned:** rustup is the version manager (like nvm); a toolchain is made of components (rustc, cargo, rust-std, clippy, rustfmt, rust-src). rust-src is the std source that rust-analyzer reads. rust-analyzer only finds `Cargo.toml` at the root or one level down, so nested exercise crates go in `linkedProjects`. A crate is one compile unit (binary with `main.rs` or library with `lib.rs`). The plan now lives in `PLAN.md`.
- **Mistakes:** none (setup, no exercise).
- **Open questions:** Cargo dependencies, `Cargo.lock` and workspaces are covered in week 3 (Phase 2); Cargo features and targets come in Phase 6.

### 2026-12-22: Side topic: doc-tools as a reading companion
- **Learned:** GitHub repos are named `owner/repo` (`samik966/doc-tools`). doc-tools has a Rust engine (a Cargo workspace in `engine/`). From now on, read real doc-tools code after passing each step: see `learn/DOC-TOOLS.md`.
- **Mistakes:** none (setup, no exercise).
- **Open questions:** none yet.

### 2026-12-22: Phase 1, step 3: functions, last-expression return
- **Learned:** Every parameter and the return type must be written in the signature. A function returns its last expression when that expression has no `;`. Adding `;` makes it a statement, so the body returns `()` and the compiler reports `expected i32, found ()`. `()` is the unit type, an empty tuple, used where JS uses `void`. Any block can be used as a value with `let y = { ... };`. Several values can be returned in a tuple and destructured at the call site. A function with no `->` returns `()`.
- **Mistakes:** Wrote `n * n` where `n * 2` was meant, which printed 441 instead of 42. Defined every function inside `main`. That compiles, but nothing outside `main` can use or test them, so they were moved to top level. Described `()` as "void/undefined". It is closer to `void`: it is a real value, not a missing one.
- **Open questions:** Can a function be called inside `println!`? Yes, as a positional argument: `println!("{}", f(x))`. Inline `{f(x)}` is not allowed, only plain variable names. `return` for early exits comes with `if` in step 4. Rounding floats for display (`97.88000000000001`) comes with formatting.

### 2026-12-22: Phase 1, step 4: control flow, ranges, `loop`
- **Learned:** `if` is an expression. Each branch is a block, both branches must have the same type, so Rust needs no ternary. Conditions must be `bool`: there is no truthiness. `for i in a..b` excludes `b` and `a..=b` includes it. `loop` repeats until `break`, and `break value;` makes the loop produce that value. `while` takes a `bool` condition, as in JS.
- **Mistakes:** In fizzbuzz, wrote `||` where `&&` was meant, so 3 and 5 printed "FizzBuzz". Used `sum += if ... { i } else { 0 }` where an `if` statement was clearer. Left `;` off some statements (`sum += i`, `println!`). That compiles because they produce `()`, but a missing `;` should only mean "this is the value I return".
- **Open questions:** Clippy suggests `n.is_multiple_of(3)` instead of `n % 3 == 0`. It is a method, so it comes in step 5. From Phase 2, `clippy -- -D warnings` makes the warning an error. The error says `found integer`, not `found i32`, because the type is not fixed yet at that point.
