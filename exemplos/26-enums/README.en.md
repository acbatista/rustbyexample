[🇧🇷 Português](README.md) | 🇺🇸 English

# 26 - Enums

Enums (enumerations) in Rust are far more powerful than in other languages: each variant can carry data of different types, functioning as a **typed and safe union**. This makes them ideal for modeling data that can take distinct forms. `match` is the natural tool for working with enums, and the compiler ensures that all cases are handled.

## Code

```rust
// Enums — types with variants

// Simple enum
enum Direcao {
    Norte,
    Sul,
    Leste,
    Oeste,
}

// Enum with associated data
enum Forma {
    Circulo(f64),          // radius
    Retangulo(f64, f64),   // width, height
    Triangulo { base: f64, altura: f64 },
}

fn main() {
    let d = Direcao::Norte;
    match d {
        Direcao::Norte => println!("Going North"),
        Direcao::Sul   => println!("Going South"),
        Direcao::Leste => println!("Going East"),
        Direcao::Oeste => println!("Going West"),
    }

    // Enums with data
    let formas = vec![
        Forma::Circulo(5.0),
        Forma::Retangulo(4.0, 6.0),
        Forma::Triangulo { base: 3.0, altura: 4.0 },
    ];

    for forma in &formas {
        let area = match forma {
            Forma::Circulo(r)              => std::f64::consts::PI * r * r,
            Forma::Retangulo(l, a)         => l * a,
            Forma::Triangulo { base, altura } => base * altura / 2.0,
        };
        println!("area: {:.2}", area);
    }
}
```

## Explanation

- `enum Direcao { Norte, Sul, Leste, Oeste }` — simple enum without data; variants accessed as `Direcao::Norte`.
- `enum Forma` — enum with heterogeneous variants: `Circulo` carries one `f64`, `Retangulo` carries two, and `Triangulo` uses named fields.
- `match d { Direcao::Norte => ... }` — `match` must cover all variants; the compiler errors if any is missing.
- `Forma::Circulo(r)` — when matching this variant, the inner `f64` value is destructured into variable `r`.
- `Forma::Triangulo { base, altura }` — destructuring a variant with named fields.
- `{:.2}` — format with 2 decimal places.

## How to Run

```bash
cargo run
```
