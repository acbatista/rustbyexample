[🇧🇷 Português](README.md) | 🇺🇸 English

# 29 - Implementations

Beyond their own methods, custom types can implement traits from the standard library, integrating them into the language's ecosystem. `Display` allows using the type with `println!("{}", ...)`, while the `Add` trait from `std::ops` allows overloading the `+` operator. This makes custom types as ergonomic as primitive types.

## Code

```rust
// Implementations — impl blocks and std traits

use std::fmt;

struct Ponto {
    x: f64,
    y: f64,
}

impl Ponto {
    fn novo(x: f64, y: f64) -> Self {
        Ponto { x, y }
    }

    fn distancia(&self, outro: &Ponto) -> f64 {
        ((self.x - outro.x).powi(2) + (self.y - outro.y).powi(2)).sqrt()
    }
}

// Implement Display for custom printing
impl fmt::Display for Ponto {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// Implement + operator with Add
use std::ops::Add;

impl Add for Ponto {
    type Output = Ponto;
    fn add(self, outro: Ponto) -> Ponto {
        Ponto::novo(self.x + outro.x, self.y + outro.y)
    }
}

fn main() {
    let p1 = Ponto::novo(1.0, 2.0);
    let p2 = Ponto::novo(4.0, 6.0);

    println!("p1: {}", p1);
    println!("p2: {}", p2);
    println!("distance: {:.2}", p1.distancia(&p2));

    let p3 = Ponto::novo(1.0, 2.0) + Ponto::novo(3.0, 4.0);
    println!("sum: {}", p3);
}
```

## Explanation

- `impl fmt::Display for Ponto` — implements the `Display` trait, enabling `{}` in `println!`.
- `fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result` — required method signature for `Display`.
- `write!(f, "({}, {})", ...)` — writes to the formatter `f`; returns `fmt::Result`.
- `impl Add for Ponto` — implements the `+` operator overload.
- `type Output = Ponto` — associated type that defines the result type of the addition.
- `fn add(self, outro: Ponto) -> Ponto` — consumes both operands (by value) and returns a new `Ponto`.
- `.powi(2)` — raises to the power of 2 (integer power).

## How to Run

```bash
cargo run
```
