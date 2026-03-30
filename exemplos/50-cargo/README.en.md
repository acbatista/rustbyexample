[🇧🇷 Português](README.md) | 🇺🇸 English

# 50 - Cargo

Cargo is Rust's official package manager and build system. It automates compilation, dependency management, test execution, code formatting, static analysis (linting), and package publishing. The `Cargo.toml` file declares metadata and dependencies, while `Cargo.lock` ensures reproducible builds by pinning the exact versions used.

## Code

```rust
// Cargo — package manager and build system

// This example demonstrates Cargo features via comments.
//
// Essential commands:
//   cargo new name       — create new project
//   cargo build          — compile
//   cargo run            — compile and run
//   cargo test           — run tests
//   cargo check          — verify without compiling binary
//   cargo add crate      — add dependency
//   cargo update         — update dependencies
//   cargo doc --open     — generate and open documentation
//   cargo fmt            — format code
//   cargo clippy         — linter
//   cargo publish        — publish to crates.io
//
// Cargo.lock ensures reproducible builds (commit in binaries, .gitignore in libs)

fn main() {
    // Access environment variables set by Cargo
    println!("package: {}", env!("CARGO_PKG_NAME"));
    println!("version: {}", env!("CARGO_PKG_VERSION"));
    println!("profile: {}",
        if cfg!(debug_assertions) { "debug" } else { "release" });
}
```

## Explanation

- `cargo new name` — creates a new package with the standard structure (`src/main.rs` and `Cargo.toml`).
- `cargo check` — checks for compile errors without producing the final binary; much faster than `cargo build`.
- `cargo clippy` — linter that suggests idiomatic improvements and detects common errors.
- `cargo fmt` — formats code according to the official Rust style.
- `env!("CARGO_PKG_NAME")` — macro that expands to the environment variable value at **compile time**; Cargo sets several like `CARGO_PKG_VERSION`, `CARGO_PKG_AUTHORS`, etc.
- `cfg!(debug_assertions)` — compile-time boolean macro; `true` in `debug` profile, `false` in `release`.
- `Cargo.lock` — should be committed in binary projects for reproducibility; in libraries, typically added to `.gitignore`.

## How to Run

```bash
cargo run
```
