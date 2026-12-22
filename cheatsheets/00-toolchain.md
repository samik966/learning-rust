# 00 Toolchain and editor setup

**One line:** rustup manages Rust versions and their parts; rust-analyzer turns VS Code into a Rust IDE.

## JS you know
```bash
nvm install 22 && nvm use 22     # pick a Node version
cat .nvmrc                       # pin it per project
npm i -D eslint prettier         # lint and format
# TS editor features rely on lib.d.ts to know built-ins like Array.map
```

## Mind map
```mermaid
mindmap
  root((Toolchain))
    rustup
      Like nvm
      Toolchains: stable, beta, nightly
      Components
      Targets, e.g. wasm32 in Phase 6
    Components
      rustc compiler
      cargo build and packages
      rust-std compiled std
      rust-src std source for the editor
      clippy linter
      rustfmt formatter
    VS Code
      rust-analyzer extension
      clippy on save
      format on save
      linkedProjects for nested crates
```

## Simple explanation
rustup is nvm for Rust: it installs a **toolchain** (one version of all Rust tools) and its **components** (the separate parts).
rust-std is the standard library already compiled; the compiler uses it.
rust-src is the readable source of that library; rust-analyzer reads it for autocomplete, hover and go-to-definition.
rust-analyzer is the language server, like tsserver plus ESLint in one.
Analogy: rust-std is the installed app, rust-src is its open-source repo.

## Example
```bash
rustup update                          # upgrade the toolchain
rustup component list --installed      # see installed parts
rustup component add rust-src          # std source for rust-analyzer
rustup target add wasm32-unknown-unknown   # later, Phase 6
rustup doc --std                       # offline std docs
```
```json
// .vscode/settings.json
{ "rust-analyzer.check.command": "clippy",
  "rust-analyzer.linkedProjects": ["learn/<phase>/<crate>/Cargo.toml"] }
```

## Common errors
| Error message | Meaning | Fix |
|---------------|---------|-----|
| rust-analyzer: "failed to discover workspace" | No `Cargo.toml` at root or one level down | Add the crate to `linkedProjects`, restart the server |
| No autocomplete on `String`/`Vec` | `rust-src` missing | `rustup component add rust-src` |
| `no such command: clippy` | Component not installed | `rustup component add clippy` |

## Rules of thumb
- Install and update Rust with rustup, never with apt.
- New exercise crate: add it to `linkedProjects`, then restart rust-analyzer.
- Pin the version per project with `rust-toolchain.toml` (the `.nvmrc` of Rust).

## Related
[01-immutability.md](01-immutability.md) · [.vscode/settings.json](../.vscode/settings.json) · [PLAN.md](../PLAN.md)
