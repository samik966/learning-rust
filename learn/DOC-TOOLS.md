# doc-tools as a real-world companion

`~/projects/doc-tools` is your own app: PDF tools that run in the browser,
with a Rust engine compiled to WebAssembly (WASM). It has about 19,000 lines
of Rust in a Cargo workspace (`engine/`). The curriculum's end goal is that
you can maintain this code yourself.

Line numbers below are for commit `b611fbf`. If they drift, search for the
function name.

## How it fits the curriculum

1. **The ladder in PLAN.md stays the same.** doc-tools adds no new steps and
   does not change their order.
2. **Read after you pass.** When you pass a step's exercise, spend 10 minutes
   reading the doc-tools code listed for that step. Answer the questions in
   your own words. The questions use only what you have learned so far.
3. **Ignore what is not taught yet.** Real code mixes many concepts. Every
   entry says what to skip and which step teaches it. Do not look it up early.
4. **Phase checkpoint.** At the end of each phase, make one small change in
   doc-tools by hand, through a branch and a pull request (PR). From Phase 2
   on, run `cargo fmt`, `cargo clippy` and `cargo test` before you push.

Paths are relative to `~/projects/doc-tools/engine/`.

## Phase 1: Foundations

| Step | Read | Notice | Ignore for now |
| --- | --- | --- | --- |
| 1 Immutability | `crates/pdf-ops/src/rotate.rs:11-32` | Count the `let` lines vs the `let mut` lines. Why do only `out` and `importer` need `mut`? | `&`, `?`, `.map`, `Vec`, `Err` |
| 2 Types | `crates/pdf-ops/src/stamp/mod.rs:69`, `wasm/pdf/src/lib.rs:23-29` | `const MAX_SIZE: f32`. The `n as u32` cast and its comment: why is it safe on wasm32? | `Result`, `.map_err` |
| 3 Functions | `crates/pdf-ops/src/stamp/mod.rs:196-198`, `crates/pdf-ops/src/compress.rs:597-599` | A whole function body that is one expression with no `;`. Parameter and return types are written out. | `.is_finite()` (method, step 5), `b"..."` (byte string, Phase 3), `.contains(&b)` (step 10) |
| 4 Control flow | `wasm/pdf/src/lib.rs:44-55` (`pack`) | Two `for` loops. In `rotate.rs:24`, `(0..count)` is a range. | `<T: AsRef<[u8]>>` (Phase 2), `iter::once` |
| 5 Structs | `crates/pdf-ops/src/input.rs:14-50` (`Files`) | Private fields, `impl` block, `Self`, `&self` methods `len` and `is_empty`. | `Arc` (side exercise), `pub(crate)` (step 14) |
| 6 Enums, `match` | `crates/pdf-ops/src/error.rs:1-48` | Variants with and without data. `code()` matches every variant. What happens if you add a variant and forget it here? | `#[derive]`, `&'static str` (Phase 2) |
| 7 `Option` | `crates/docx/src/styles.rs:67-74` (`twips`) | `Option<f32>` means "maybe no measure". `.or_else` tries a fallback. | the closure `\|\| ...` (step 13) |
| 8 `Result`, `?` | `crates/pdf-ops/src/info.rs:8-13` (`page_count`) | Early `return Err(...)`. `?` passes the open error up. | `Files` internals |
| 9 Ownership | `wasm/pdf/src/lib.rs:16-20` (`merge`) | `data: Vec<u8>` is moved in. Who owns the bytes after the call? | `#[wasm_bindgen]` (Phase 6) |
| 10 Borrowing | `crates/pdf-ops/src/rotate.rs:11` | `file: &Files` and `turns: &[u8]` are borrowed, not owned. Why is that the right choice here? | |
| 11 `String`/`&str` | `crates/docx/src/styles.rs:67` | `value: &str` in, number out: no copy of the text. | |
| 12 `Vec`, `HashMap` | `crates/docx/src/numbering.rs:151-155` | `HashMap<String, Abstract>` keyed by Word's numbering ids. | the struct contents |
| 13 Iterators, closures | `crates/pdf-ops/src/rotate.rs:20-25`, `crates/pdf-ops/src/input.rs:53-58` (`mentions`) | `.map(...).collect()` builds the page list. `.windows(n).any(...)` searches bytes. | |
| 14 Modules | `crates/pdf-ops/src/lib.rs` | `mod` declares files, `pub use` picks what the crate exports. | `#![cfg_attr(...)]` (Phase 2) |

**Phase 1 checkpoint:** read `crates/pdf-ops/src/rotate.rs:1-32` and explain
every line aloud. Then, on a branch, improve one doc comment you found
unclear, and open a PR.

## Later phases: where to look

| Phase | Read | Checkpoint task in doc-tools |
| --- | --- | --- |
| 2 Idiomatic core | `crates/pdf-ops/src/error.rs` (`Display`, `std::error::Error`), `crates/docx/src/error.rs:48` (`From`), `crates/pdf-ops/src/import.rs:36` (`From<usize>`), `crates/pdf-image/src/lib.rs:48` (`trait Sink`), `#[cfg(test)]` modules, `Cargo.toml` workspace and `[workspace.lints]` | Add a test for an untested error path in `pdf-ops` |
| 3 I/O and performance | `wasm/pdf/src/lib.rs` (`pack`, `to_le_bytes`, `Cow` in `compress_prepare`), `crates/docx/src/zip.rs`, `crates/typeset/src/font/sfnt.rs` (`checked_add`, `get` instead of indexing) | Explain why `indexing_slicing = "deny"` exists, then find one place it changed the code |
| 4 Zero-copy parsing | `crates/pdf-ops/src/input.rs` (`Files`: one buffer, many views), `crates/docx/src/xml.rs`, structs with `<'a>` in `crates/typeset/src/layout.rs` | Trace one DOCX paragraph from `xml.rs` to `typeset` |
| 5 API design | `pub use` lists in each `lib.rs`, the `//!` and `///` doc comments, `docs/adr/` | Write a doc test for `page_count` |
| 6 WASM | `wasm/*/src/lib.rs`, `[profile.release]` in `Cargo.toml`, `scripts/build-engine.sh`, `docs/adr/0001-rust-wasm-engines.md` | Measure the size of the `.wasm` output, then explain each `profile.release` line |
| 7 Testing and release | `.github/workflows/ci.yml`, `rust-toolchain.toml`, pinned `=x.y.z` versions, `docs/DEPENDENCIES.md`, `CONTRIBUTING.md` | Explain why every dependency version is pinned with `=` |

doc-tools has no `unsafe` code: `unsafe_code = "forbid"` is set in the
workspace. Phase 6's `unsafe` work stays in exercises.
