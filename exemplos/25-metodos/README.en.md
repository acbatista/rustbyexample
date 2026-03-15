[🇧🇷 Português](README.md) | 🇺🇸 English

# 25 - Methods

Methods are functions associated with a type, defined inside an `impl` block. The first parameter of an instance method is always `self` (or a reference to it): `&self` for reading, `&mut self` for modification, and `self` to consume the instance. Functions inside `impl` that do not receive `self` are called **associated functions** and are invoked with `::` — the conventional constructor `novo` is the most common example.

## Code

```rust
// Methods — functions associated with structs

struct Retangulo {
    largura: f64,
    altura: f64,
}

impl Retangulo {
    // Associated function (conventional constructor)
    fn novo(largura: f64, altura: f64) -> Self {
        Retangulo { largura, altura }
    }

    // Instance method: first parameter is &self
    fn area(&self) -> f64 {
        self.largura * self.altura
    }

    fn perimetro(&self) -> f64 {
        2.0 * (self.largura + self.altura)
    }

    // Method that modifies the receiver
    fn escalar(&mut self, fator: f64) {
        self.largura *= fator;
        self.altura *= fator;
    }

    fn e_quadrado(&self) -> bool {
        self.largura == self.altura
    }
}

fn main() {
    let mut r = Retangulo::novo(5.0, 3.0);
    println!("area: {}", r.area());
    println!("perimeter: {}", r.perimetro());
    println!("is square: {}", r.e_quadrado());

    r.escalar(2.0);
    println!("after scaling: {}x{}", r.largura, r.altura);
}
```

## Explanation

- `impl Retangulo { ... }` — implementation block where methods and associated functions are defined.
- `fn novo(...) -> Self` — associated function (no `self`); `Self` is an alias for the current type (`Retangulo`). Called with `Retangulo::novo(...)`.
- `fn area(&self) -> f64` — read-only instance method; `&self` borrows the instance without consuming it.
- `fn escalar(&mut self, fator: f64)` — mutable method; requires the instance to be `mut` at the call site.
- `Retangulo { largura, altura }` — when the variable name matches the field name, the `: value` part can be omitted (field init shorthand).
- `self.largura *= fator` — modifies the field directly via the mutable reference.

## How to Run

```bash
cargo run
```
