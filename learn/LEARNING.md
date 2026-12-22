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
