[🇧🇷 Português](README.md) | 🇺🇸 English

# 14 - Tuples

Tuples are fixed-size collections that can group values of **different types**. They are useful for returning multiple values from a function without needing to create a struct. Elements are accessed by numeric index using dot notation (`.0`, `.1`, etc.) or extracted all at once via destructuring. The empty tuple `()` is called the "unit type" and represents the absence of a meaningful value.

## Code

```rust
// Tuples — grouping values of different types

fn main() {
    // Tuple with different types
    let pessoa: (&str, u32, f64) = ("Alice", 30, 1.65);

    // Access elements by index with dot notation
    println!("name: {}", pessoa.0);
    println!("age: {}", pessoa.1);
    println!("height: {}", pessoa.2);

    // Destructuring
    let (nome, idade, altura) = pessoa;
    println!("{} is {} years old and {}m tall", nome, idade, altura);

    // Unit tuple () — "empty" type
    let vazia: () = ();
    println!("empty tuple: {:?}", vazia);

    // Functions can return tuples
    let (min, max) = min_max(3, 7);
    println!("min={}, max={}", min, max);
}

fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}
```

## Explanation

- `(&str, u32, f64)` — type of a tuple with three elements of different types.
- `pessoa.0`, `pessoa.1`, `pessoa.2` — positional index access with dot notation.
- `let (nome, idade, altura) = pessoa` — destructuring: extracts the three values into individual variables at once.
- `()` — unit type; it is the implicit return type of functions that return no value, and can also be used as a marker.
- `-> (i32, i32)` — function that returns a tuple with two integers.
- `let (min, max) = min_max(3, 7)` — destructuring directly on the function return value.

## How to Run

```bash
cargo run
```
