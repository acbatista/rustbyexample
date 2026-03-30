[🇧🇷 Português](README.md) | 🇺🇸 English

# 49 - Packages

A **package** is a collection of one or more crates managed by Cargo, defined by a `Cargo.toml` file. A package can contain at most one library crate (`src/lib.rs`) and as many binary crates as needed (`src/main.rs` and `src/bin/*.rs`). A package can also contain integration tests in `tests/` and examples in `examples/`.

## Code

```rust
// Packages — packages managed by Cargo

// A package contains one or more crates and a Cargo.toml.
//
// Rules:
// - At most 1 library crate (src/lib.rs)
// - Any number of binary crates (src/main.rs and src/bin/*.rs)
//
// Typical structure:
//   my-package/
//   ├── Cargo.toml
//   ├── src/
//   │   ├── main.rs      ← main binary crate
//   │   ├── lib.rs       ← library crate (optional)
//   │   └── bin/
//   │       └── other.rs ← additional binary crate
//   └── tests/
//       └── integration.rs

fn main() {
    println!("This is the package's main binary.");
    println!("Run: cargo run");
    println!("To list binaries: cargo build --bins");
}
```

## Explanation

- **Package** — directory with a `Cargo.toml` that describes metadata (name, version, dependencies) and organizes the crates.
- `src/main.rs` — root file of the main binary crate; its name in `Cargo.toml` matches the package name.
- `src/lib.rs` — root file of the library crate (optional); can be imported by the binary crate of the same package.
- `src/bin/other.rs` — additional binary crate; run with `cargo run --bin other`.
- `tests/` — integration tests that compile separately and import the library crate.
- `cargo build --bins` — compiles all binary crates in the package.
- A package can have zero library crates, but must have at least one crate (binary or library).

## How to Run

```bash
cargo run
```
