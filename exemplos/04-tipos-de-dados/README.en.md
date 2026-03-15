[🇧🇷 Português](README.md) | 🇺🇸 English

# 04 - Data Types

Rust is a statically and strongly typed language: every value has a type known at compile time. Primitive types include signed and unsigned integers of various widths, floating-point numbers, booleans, and the `char` type, which represents a 4-byte Unicode character (and can therefore store emojis and other non-ASCII symbols).

## Code

```rust
// Data Types — Rust's primitive types

fn main() {
    // Signed integers: i8, i16, i32, i64, i128, isize
    let inteiro: i32 = -100;

    // Unsigned integers: u8, u16, u32, u64, u128, usize
    let positivo: u32 = 200;

    // Floating point: f32 and f64
    let flutuante: f64 = 3.14;

    // Boolean
    let verdadeiro: bool = true;
    let falso: bool = false;

    // Character (Unicode, 4 bytes)
    let letra: char = 'R';
    let emoji: char = '🦀';

    println!("integer: {}", inteiro);
    println!("unsigned: {}", positivo);
    println!("float: {}", flutuante);
    println!("bool: {} and {}", verdadeiro, falso);
    println!("char: {} {}", letra, emoji);
}
```

## Explanation

- `i32`, `i64`, etc. — **signed** integers (can be negative); the number indicates the bit width.
- `u32`, `u64`, etc. — **unsigned** integers (positive or zero only).
- `isize` / `usize` — integers whose size depends on the architecture (32 or 64 bits); `usize` is the default type for indices.
- `f64` — 64-bit floating point (default); `f32` exists for situations where lower precision is acceptable.
- `bool` — can only be `true` or `false`; Rust does not implicitly convert other types to `bool`.
- `char` — always 4 bytes (Unicode scalar value); uses single quotes `' '`, unlike strings which use `" "`.

## How to Run

```bash
cargo run
```
