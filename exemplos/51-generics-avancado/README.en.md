[🇧🇷 Português](README.md) | 🇺🇸 English

# 51 - Advanced Generics

Advanced generics in Rust include structs and implementations with multiple type parameters, conditional implementations (methods available only when the type satisfies certain bounds), and phantom types. `PhantomData<T>` allows a struct to "carry" type information at compile time without storing any data at runtime — useful for enforcing type safety in unit-of-measure abstractions, state machines, and other invariants.

## Code

```rust
// Advanced Generics — advanced techniques with generics

use std::fmt::Display;

// Generic type with multiple parameters
struct Par<T, U> {
    primeiro: T,
    segundo: U,
}

impl<T: Display, U: Display> Par<T, U> {
    fn mostrar(&self) {
        println!("({}, {})", self.primeiro, self.segundo);
    }
}

// Conditional implementation: maior only available if T: Display + PartialOrd
impl<T: Display + PartialOrd> Par<T, T> {
    fn maior(&self) -> &T {
        if self.primeiro > self.segundo {
            &self.primeiro
        } else {
            &self.segundo
        }
    }
}

// Phantom types: type parameter only for type safety
use std::marker::PhantomData;

struct Unidade<T> {
    valor: f64,
    _tipo: PhantomData<T>,
}

struct Metros;
struct Quilos;

fn main() {
    let p = Par { primeiro: 10, segundo: 20 };
    p.mostrar();
    println!("larger: {}", p.maior());

    let distancia: Unidade<Metros> = Unidade { valor: 1.5, _tipo: PhantomData };
    let massa: Unidade<Quilos>     = Unidade { valor: 70.0, _tipo: PhantomData };
    println!("distance: {}m, mass: {}kg", distancia.valor, massa.valor);
    // let errado: Unidade<Metros> = massa; // TYPE ERROR!
}
```

## Explanation

- `struct Par<T, U>` — struct with two independent type parameters.
- `impl<T: Display, U: Display> Par<T, U>` — implementation available only when both types implement `Display`.
- `impl<T: Display + PartialOrd> Par<T, T>` — conditional implementation: the `maior` method only exists on `Par<T, T>` (same type in both positions) and when `T: PartialOrd`.
- `PhantomData<T>` — occupies zero bytes at runtime; tells the compiler that the struct conceptually "owns" `T`.
- `Unidade<Metros>` and `Unidade<Quilos>` are distinct types; the compiler prevents cross-assignments.
- `struct Metros;` and `struct Quilos;` — unit structs used only as type markers.

## How to Run

```bash
cargo run
```
