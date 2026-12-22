# Learn Rust from JavaScript

Dec 12, 2026

You learn Rust from zero to advanced in small steps, one concept at a time, with Claude acting as a tutor who explains and reviews instead of writing the code for you.

## Goal and approach

Each concept is learned through a small exercise crate, explained back in your own words, and condensed into a one-screen cheat sheet. Apply what you learn in a project of your own as you go.

- **Rule 1:** you write the code. Claude explains the concept first, then reviews your attempt.
- **Rule 2:** every compiler error gets explained before it is fixed.
- **Rule 3:** every phase ends with a checkpoint you must pass before moving on.
- **Rule 4:** measure early. From Phase 3 on, benchmark and profile what you write.

**What this does not cover well:** async/tokio, procedural macros and heavy concurrency are only touched lightly. Optional side exercises for them are in the checklist below.

**Pace:** 2 to 3 hours a day for 13 weeks gives roughly 180 to 270 hours across 7 phases. Phases 1 to 3 are the hardest; the borrow checker stops fighting you around the end of Phase 2.

## Layout

```text
learning-rust/                <- open Claude here, tutor mode
  CLAUDE.md                   tutor rules
  learn/
    LEARNING.md               log of concepts, mistakes, questions
    p01-foundations/          one tiny crate per topic exercise
    p02-idiomatic-core/
  cheatsheets/                one file per topic
    _TEMPLATE.md
```

## Teaching method: from JavaScript to Rust

Every topic follows the same loop, starting from what you already know in JS or TypeScript and adding one new idea at a time.

1. **JS first:** the version you know, in 5 lines.
2. **Rust equivalent:** the same thing in Rust, side by side.
3. **What differs and why:** one plain-words analogy, no unexplained jargon.
4. **Exercise (5 to 15 minutes):** you solve it; Claude reviews. Hints come in steps: a nudge, then a skeleton with TODOs, then the solution only if you say "show me". Exercises use only concepts already taught.
5. **Explain it back:** 3 to 5 lines in your own words; Claude corrects gently.
6. **Cheat sheet:** Claude writes it from your explanation and corrects any gaps.

A new topic starts only after the previous exercise passes.

**Phase 1 ladder (weeks 1-2)**

| Step | You know from JS | Rust topic | Analogy | Exercise |
| --- | --- | --- | --- | --- |
| 1 | `const` / `let` | Immutable by default, `let mut`, shadowing | Everything is `const` unless you ask | Fix 5 "cannot assign twice" errors |
| 2 | `number`, `string`, `boolean` | Typed integers, floats, `bool`, `char`, tuples | TypeScript with sizes | Typed conversions: Celsius to Fahrenheit, overflow, `as` casts |
| 3 | Functions, expressions | Functions, last-expression return, no `;` | Like arrow functions that return the last line | Write `fizzbuzz` as a function |
| 4 | `if`, `for`, `while` | Control flow, ranges, `loop` | Same ideas, `if` is an expression | Sum even numbers in a range |
| 5 | Classes and objects | `struct`, `impl`, methods, `&self` | A class with fields and methods kept separate | A `Rect` struct with `area()` |
| 6 | TS discriminated unions | `enum` with data, `match` | A union whose cases carry data, and the compiler checks you covered them all | A `Shape` enum (circle, rectangle, triangle) with `area()` |
| 7 | `null`, `undefined` | `Option<T>` | A box that is either full or empty, and you must open it safely | Safe division that returns `None` for a zero divisor |
| 8 | `try`/`catch`, `throw` | `Result<T, E>` and `?` | Errors are return values, not surprises | Parse a number, propagate the error |
| 9 | Objects share references; GC cleans up | Ownership, move, `Copy` vs `Clone` | One key to a house: give it away and you no longer have it | Predict which lines fail, then fix them |
| 10 | Passing objects around | Borrowing: `&T`, `&mut T` | Lending a book: many readers, or one editor, never both | Fix three borrow-checker errors |
| 11 | `string` | `String` vs `&str` | An owned notebook vs a view of a page | Reverse words without cloning |
| 12 | `Array`, `Map` | `Vec`, `HashMap`, slices | Arrays and maps that know their element types | Word counter |
| 13 | `map`, `filter`, `reduce` | Iterators and closures | Same chain, but lazy until collected | Rewrite step 12 with iterators |

Each later phase gets its own ladder in the same format; ask Claude to generate it at the start of that phase.

## Cheat-sheet format

Each topic gets one short Markdown file in `cheatsheets/`, built from this template. Keep it to one screen: if it needs more, the topic should be split.

```markdown
# 01 Ownership

**One line:** <the idea in one sentence>

## JS you know
<3 to 5 lines of JS or TS>

## Mind map
<a Mermaid mindmap block: the topic in the middle, branches for rules, examples, pitfalls>

## Simple explanation
<5 lines, plain words, one analogy>

## Example
<the smallest Rust code that shows it, with comments>

## Common errors
| Error message | Meaning | Fix |

## Rules of thumb
- <3 to 5 bullets>

## Related
<links to other cheat sheets and the exercise folder>
```

Claude writes each sheet after you have explained the topic back in your own words, so it can fix gaps in your understanding as it writes. Here is a worked mind map for ownership, in the format each sheet uses:

```mermaid
mindmap
  root((Ownership))
    Rules
      One owner at a time
      Assigning moves the value
      Dropped when the owner leaves scope
    Borrowing
      Many readers with an ampersand
      One writer with ampersand mut
      Never both at once
    Copy and Clone
      Copy for small simple types
      Clone is an explicit deep copy
    From JavaScript
      Objects are shared by reference
      Rust has one owner who decides
```


## Curriculum: 7 phases in 13 weeks

Weeks assume 2 to 3 hours a day. If you fall behind, slow down rather than skipping checkpoints.

| Phase | Weeks | Rust concepts | Checkpoint |
| --- | --- | --- | --- |
| 1. Foundations | 1-2 | Cargo, types, functions, control flow, structs, enums, `match`, `Option`/`Result`, ownership, borrowing, `String` vs `&str`, collections, iterators, modules | Explain move vs borrow aloud; Rustlings basics without hints |
| 2. Idiomatic core | 3-4 | Traits, generics, iterators and closures in depth, lifetimes, error types with `thiserror`, `From` and `?`, unit tests, workspaces | Fix a lifetime error unaided; write a generic function with trait bounds |
| 3. I/O and performance | 5-6 | `Read`/`Write`, `BufRead`, `Cow`, byte handling, avoiding allocation, `criterion`, flamegraphs | Process a large file in bounded memory; benchmark and speed up a hot loop |
| 4. Zero-copy parsing | 7-8 | Lifetimes on structs, borrowing from input, state machines, parser crates | Parse a file format without copying its input |
| 5. API design | 9-10 | Builder pattern, `Drop`/RAII, feature flags, Rust API Guidelines, doc tests | Design a small public API with docs and doc tests |
| 6. Unsafe, FFI and WASM | 11-12 | FFI, `unsafe`, memory layout, boundary cost, Cargo features, `wasm-bindgen`, `wasm-opt`, `twiggy` | Call Rust from JS through WASM; justify every `unsafe` block |
| 7. Testing and release | 13 | `proptest`, `cargo-fuzz`, `miri`, semver, CI, publishing | Property-test and fuzz a parser; explain a semver-breaking change |

## Advanced topics and best practices checklist

Tick items off as you can explain and use them. Topics covered only lightly have a short side exercise instead.

**Best practices to apply from day one**

- [ ] `cargo fmt` and `cargo clippy -- -D warnings` clean before every commit
- [ ] Library-style code never uses `unwrap()` or `expect()`; errors are typed
- [ ] Public API is small, documented, and has doc tests
- [ ] Prefer borrowing over cloning; justify every `clone()`
- [ ] Every `unsafe` block has a `// SAFETY:` comment and a test
- [ ] Every dependency is justified by size and speed (`cargo tree`, `cargo bloat`)
- [ ] `rust-toolchain.toml` pins the toolchain; MSRV is stated
- [ ] `cargo-deny` and `cargo-audit` run in CI

**Advanced topics**

- [ ] Lifetimes in structs and zero-copy parsing
- [ ] Trait design: `Iterator`, `From`, `AsRef`, extension traits
- [ ] Cargo features, workspaces, and optional dependencies
- [ ] Profiling: `criterion`, flamegraph, allocation counting
- [ ] `unsafe`, FFI, and WASM memory layout
- [ ] Size optimization: `opt-level="z"`, LTO, `codegen-units=1`, `panic="abort"`, `wasm-opt`
- [ ] Property testing, fuzzing, and `miri`

**Side exercises for lightly covered topics (about 1 evening each)**

- [ ] `async` and `tokio`: download a file over HTTP and stream it to disk
- [ ] Declarative macros: write a `hashmap!` macro
- [ ] Procedural macros: a small derive that lists a struct's field names
- [ ] Smart pointers and interior mutability: `Rc`, `RefCell`, `Arc<Mutex<_>>`
- [ ] Pin and `Future` internals, only after the async exercise
- [ ] SIMD: speed up a byte search with `memchr` and then `std::arch`

## Resources, tooling and weekly routine

Use two or three resources per phase, not all of them. Versions and crate APIs change, so confirm details on docs.rs and in the official docs rather than trusting any tutor, including Claude. These come from memory and were not re-checked today.

| Need | Resource | Use in phase |
| --- | --- | --- |
| Core language | The Rust Programming Language ("the Book"), Rust by Example | 1-2 |
| Hands-on drills | Rustlings | 1-2 |
| Deeper language | Programming Rust (O'Reilly), Rust for Rustaceans (Jon Gjengset) | 2-5 |
| Performance | The Rust Performance Book | 3-6 |
| API design | Rust API Guidelines | 5 |
| Unsafe and FFI | The Rustonomicon | 6 |
| WASM | `wasm-bindgen` guide; check whether the older Rust and WebAssembly book is still maintained | 6 |
| Concurrency | Rust Atomics and Locks (Mara Bos) | Stretch |

**Tools to install early:** `rustup`, `rust-analyzer`, `cargo-watch`, `cargo-expand`, `cargo-bloat`, `cargo-flamegraph`, `criterion`, `wasm-pack`, `wasm-opt`, `twiggy`, `cargo-fuzz`, `cargo-deny`, `miri`.

**Daily routine (2 to 3 hours)**

1. 30 to 45 minutes: read the concept or do Rustlings exercises, with no AI help.
2. About 90 minutes: do the exercise, or apply the concept in your own project; ask Claude only for hints.
3. 15 to 30 minutes: Claude reviews your code, then you write the `LEARNING.md` entry.
4. Once a week: Claude quizzes you on the week, and anything you miss goes into next week's plan. Keep one lighter day to avoid burnout.

**Prompts worth reusing**

- "Explain this error as if the borrow checker were a person with a reason."
- "Review this like a senior Rust reviewer and rank the issues."
- "Quiz me on this phase with 5 questions, then grade my answers."
- "Show me the idiomatic version, then explain what changed and why."
