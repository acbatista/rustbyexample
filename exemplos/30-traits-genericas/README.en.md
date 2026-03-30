[🇧🇷 Português](README.md) | 🇺🇸 English

# 30 - Generic Traits

Generic traits combine the power of generics with the flexibility of traits. Multiple bounds on the same type parameter can be required using `+`, and the `where` clause offers a more readable syntax for cases with many bounds. Traits with **associated types** (`type Saida`) are an alternative to type parameters in traits, useful when the relationship between the implementing type and the output type is one-to-one.

## Code

```rust
// Generic Traits — combining generics and traits

use std::fmt::Display;

// Generic function with multiple trait bounds
fn imprimir_maior<T: PartialOrd + Display>(a: T, b: T) {
    if a > b {
        println!("larger: {}", a);
    } else {
        println!("larger: {}", b);
    }
}

// Trait with associated type
trait Conversor {
    type Saida;
    fn converter(&self) -> Self::Saida;
}

struct Celsius(f64);

impl Conversor for Celsius {
    type Saida = f64; // Fahrenheit
    fn converter(&self) -> f64 {
        self.0 * 9.0 / 5.0 + 32.0
    }
}

// where clause for more readable bounds
fn comparar_e_mostrar<T>(a: T, b: T) -> bool
where
    T: PartialOrd + Display,
{
    println!("comparing {} and {}", a, b);
    a > b
}

fn main() {
    imprimir_maior(10, 20);
    imprimir_maior(3.14, 2.71);

    let temp = Celsius(100.0);
    println!("100°C = {}°F", temp.converter());

    println!("5 > 3? {}", comparar_e_mostrar(5, 3));
}
```

## Explanation

- `T: PartialOrd + Display` — multiple bounds with `+`; `T` must implement both traits.
- `trait Conversor { type Saida; }` — associated type: each implementation concretely defines what `Saida` is.
- `impl Conversor for Celsius { type Saida = f64; }` — `Celsius` declares that its conversion output is `f64`.
- `self.0` — accesses the first field of a tuple struct.
- `where T: PartialOrd + Display` — `where` clause: equivalent to inline bounds, but improves readability when there are many bounds.
- The conversion from Celsius to Fahrenheit is `°C × 9/5 + 32`.

## How to Run

```bash
cargo run
```
