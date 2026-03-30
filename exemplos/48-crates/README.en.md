[🇧🇷 Português](README.md) | 🇺🇸 English

# 48 - Crates

A **crate** is the smallest unit of compilation in Rust. It can be a binary crate (contains `fn main()` and produces an executable) or a library crate (no `fn main()`, imported by other projects). The entry file for a binary crate is `src/main.rs`, and for a library it is `src/lib.rs`. The ecosystem of external crates is managed by Cargo and published on [crates.io](https://crates.io).

## Code

```rust
// Crates — Rust's compilation unit

// A crate is a binary or a library.
// This file demonstrates how to use external crates.
//
// The Cargo.toml for this example already includes the dependencies.
// To add a crate: `cargo add crate_name`
//
// Example: rand for random numbers

fn main() {
    // std is the standard crate, always available
    use std::collections::HashMap;
    let mut map: HashMap<&str, i32> = HashMap::new();
    map.insert("rust", 2010);
    println!("rust appeared in: {:?}", map.get("rust"));

    // Crate types:
    // - Binary crate (bin): has fn main(), produces an executable
    // - Library crate (lib): no fn main(), imported by others

    // Crate root = entry file (main.rs for bin, lib.rs for lib)
    println!("This is a binary crate.");
    println!("The root file is src/main.rs");
}
```

## Explanation

- **Binary crate** — has `fn main()`, produces an executable. The root file is `src/main.rs`.
- **Library crate** — no `fn main()`, exports items for other projects. The root file is `src/lib.rs`.
- `use std::collections::HashMap` — imports `HashMap` from the `std` crate (standard library), always available without a `Cargo.toml` declaration.
- `cargo add crate_name` — Cargo command to add an external dependency to `Cargo.toml`.
- `map.get("rust")` — returns `Option<&i32>`; printed with `{:?}` (debug format) shows `Some(2010)`.
- The **crate root** is the file the compiler reads first when compiling the crate.

## How to Run

```bash
cargo run
```
