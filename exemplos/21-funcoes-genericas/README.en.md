[🇧🇷 Português](README.md) | 🇺🇸 English

# 21 - Generic Functions

Generic functions allow writing code that works with multiple types without duplication. In Rust, type parameters are declared between `<>` after the function name and can have trait bounds that define which operations are allowed on them. The compiler generates specialized versions for each type used (monomorphization), with no runtime performance overhead.

## Code

```rust
// Generic Functions — code that works with multiple types

fn main() {
    // The maior<T> function works with any type that implements PartialOrd
    println!("larger: {}", maior(10, 20));
    println!("larger: {}", maior(3.14, 2.71));
    println!("larger: {}", maior('a', 'z'));

    // Generic wrapper
    let embrulho = embrulhar(42);
    println!("wrapped: {:?}", embrulho);
}

// T must implement PartialOrd for comparison
fn maior<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// Generic return
fn embrulhar<T>(valor: T) -> Vec<T> {
    vec![valor]
}
```

## Explanation

- `fn maior<T: PartialOrd>(a: T, b: T) -> T` — declares a type parameter `T` with the `PartialOrd` bound, required to use the `>` operator.
- `maior(10, 20)` — the compiler infers `T = i32` and generates a specialized version of the function.
- `maior('a', 'z')` — the same function reused with `T = char`, which also implements `PartialOrd`.
- `fn embrulhar<T>(valor: T) -> Vec<T>` — generic function without a bound; works with any type.
- `vec![valor]` — creates a vector with a single element of type `T`.
- **Monomorphization**: the compiler generates separate, optimized code for each type used, with no runtime overhead.

## How to Run

```bash
cargo run
```
