[🇧🇷 Português](README.md) | 🇺🇸 English

# 22 - Closures

Closures are anonymous functions that can be stored in variables, passed as arguments, and — unlike regular functions — **capture variables from the environment in which they were created**. In Rust, closures implement one of three traits: `Fn` (capture by reference), `FnMut` (capture by mutable reference), or `FnOnce` (capture by value, consuming the variable). They are widely used with iterators such as `.map()` and `.filter()`.

## Code

```rust
// Closures — anonymous functions that capture the environment

fn main() {
    // Simple closure
    let somar_um = |x| x + 1;
    println!("somar_um(5) = {}", somar_um(5));

    // Closure with annotated types
    let multiplicar = |x: i32, y: i32| -> i32 { x * y };
    println!("3 * 4 = {}", multiplicar(3, 4));

    // Closure capturing a variable from the environment (by reference)
    let base = 10;
    let adicionar_base = |x| x + base;
    println!("5 + base = {}", adicionar_base(5));

    // Closures with iterators
    let numeros = vec![1, 2, 3, 4, 5];
    let dobrados: Vec<i32> = numeros.iter().map(|&x| x * 2).collect();
    println!("doubled: {:?}", dobrados);

    let pares: Vec<&i32> = numeros.iter().filter(|&&x| x % 2 == 0).collect();
    println!("evens: {:?}", pares);

    // Closure as parameter (Fn, FnMut, FnOnce)
    aplicar(5, |x| println!("applying: {}", x * x));
}

fn aplicar<F: Fn(i32)>(valor: i32, f: F) {
    f(valor);
}
```

## Explanation

- `|x| x + 1` — closure syntax; parameters between `|`; body follows (no braces for simple expressions).
- `|x: i32, y: i32| -> i32 { x * y }` — closures can have annotated types, though they are usually inferred.
- `let adicionar_base = |x| x + base` — captures `base` from the surrounding environment by reference.
- `numeros.iter().map(|&x| x * 2).collect()` — `map` transforms each element; `collect` materializes the iterator into a `Vec`.
- `.filter(|&&x| x % 2 == 0)` — `filter` selects elements; the double dereference `&&x` is needed due to the iterator's type.
- `fn aplicar<F: Fn(i32)>` — function that accepts any closure implementing `Fn(i32)`.

## How to Run

```bash
cargo run
```
