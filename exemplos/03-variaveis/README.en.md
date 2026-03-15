[🇧🇷 Português](README.md) | 🇺🇸 English

# 03 - Variables

In Rust, variables are immutable by default — a design choice that favors safety and code predictability. To make a variable mutable, the `mut` keyword must be used explicitly. The Rust compiler also has type inference, eliminating the need for annotations in most cases, although you can annotate the type manually for clarity.

## Code

```rust
// Variables — declaration and mutability

fn main() {
    // By default, variables are immutable
    let x = 5;
    println!("x = {}", x);

    // To make mutable, use `mut`
    let mut y = 10;
    println!("y before = {}", y);
    y = 20;
    println!("y after = {}", y);

    // Rust infers the type, but you can annotate it
    let z: i32 = 42;
    println!("z = {}", z);

    // Unused variables: prefix with _
    let _nao_usada = 99;
}
```

## Explanation

- `let x = 5` — declares an immutable variable. Trying to reassign `x` would cause a compile error.
- `let mut y = 10` — the `mut` keyword makes `y` mutable, allowing `y = 20` later.
- `let z: i32 = 42` — explicit type annotation; `i32` is a signed 32-bit integer.
- `let _nao_usada = 99` — the `_` prefix tells the compiler not to emit an unused variable warning.
- `{}` inside `println!` is a placeholder for formatted printing.

## How to Run

```bash
cargo run
```
