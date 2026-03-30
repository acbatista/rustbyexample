[🇧🇷 Português](README.md) | 🇺🇸 English

# 47 - Modules

Modules organize code into hierarchical namespaces, control the visibility of items, and avoid name conflicts. By default, all items (functions, structs, enums) are **private** to the module. The `pub` keyword makes them public. Modules can be declared inline with `mod { }` or in separate files. The `use` directive imports items into the current scope, and aliases can be created with `as`.

## Code

```rust
// Modules — organizing code in modules

// Inline module declaration
mod matematica {
    // By default, items are private
    // `pub` makes them accessible outside the module
    pub fn somar(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn subtrair(a: i32, b: i32) -> i32 {
        a - b
    }

    // Submodule
    pub mod avancado {
        pub fn potencia(base: i32, exp: u32) -> i32 {
            base.pow(exp)
        }
    }
}

// Import with use
use matematica::somar;
use matematica::avancado::potencia;

fn main() {
    println!("3 + 4 = {}", somar(3, 4));
    println!("10 - 3 = {}", matematica::subtrair(10, 3));
    println!("2^10 = {}", potencia(2, 10));

    // Import multiple items
    use matematica::{somar as add, subtrair as sub};
    println!("add(1,2)={}, sub(5,3)={}", add(1, 2), sub(5, 3));
}
```

## Explanation

- `mod matematica { ... }` — declares an inline module named `matematica`.
- `pub fn somar(...)` — `pub` makes the function visible outside the module; without `pub`, it would only be accessible inside `matematica`.
- `pub mod avancado { ... }` — public submodule inside `matematica`.
- `use matematica::somar` — imports `somar` into the current scope, allowing it to be called without the `matematica::` prefix.
- `matematica::subtrair(10, 3)` — full-path call, without `use`.
- `use matematica::{somar as add, subtrair as sub}` — imports multiple items and creates aliases with `as`.
- `base.pow(exp)` — integer power method.

## How to Run

```bash
cargo run
```
