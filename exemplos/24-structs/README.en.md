[🇧🇷 Português](README.md) | 🇺🇸 English

# 24 - Structs

Structs are custom data types that group related fields under a single name. Rust offers three forms of struct: structs with named fields (the most common form), tuple structs (fields accessed by numeric position), and unit structs (no fields, used as markers or to implement traits). To create an instance based on another with only some fields changed, there is the struct update syntax `..`.

## Code

```rust
// Structs — custom data structures

// Struct with named fields
struct Ponto {
    x: f64,
    y: f64,
}

// Tuple struct (unnamed fields)
struct Cor(u8, u8, u8);

// Unit struct (no fields)
struct Marcador;

fn main() {
    // Instantiate struct
    let p = Ponto { x: 3.0, y: 4.0 };
    println!("point: ({}, {})", p.x, p.y);

    // Mutable struct
    let mut p2 = Ponto { x: 0.0, y: 0.0 };
    p2.x = 1.5;
    println!("p2.x = {}", p2.x);

    // Struct update syntax
    let p3 = Ponto { x: 10.0, ..p2 };
    println!("p3: ({}, {})", p3.x, p3.y);

    // Tuple struct
    let vermelho = Cor(255, 0, 0);
    println!("red: ({}, {}, {})", vermelho.0, vermelho.1, vermelho.2);

    // Unit struct
    let _m = Marcador;
}
```

## Explanation

- `struct Ponto { x: f64, y: f64 }` — struct with named fields; each field has a name and type.
- `let p = Ponto { x: 3.0, y: 4.0 }` — instantiation using field initialization syntax.
- `p.x` — named field access with dot notation.
- `let mut p2 = ...` — the entire struct must be declared `mut` for any field to be modifiable.
- `Ponto { x: 10.0, ..p2 }` — update syntax: copies the unspecified fields from `p2`.
- `struct Cor(u8, u8, u8)` — tuple struct; fields accessed as `vermelho.0`, `vermelho.1`, `vermelho.2`.
- `struct Marcador` — unit struct with no fields; occupies zero bytes; useful as a type token.

## How to Run

```bash
cargo run
```
