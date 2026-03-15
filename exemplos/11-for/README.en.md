[🇧🇷 Português](README.md) | 🇺🇸 English

# 11 - For

The `for` loop in Rust iterates over any value that implements the `Iterator` trait. This includes numeric ranges created with `..` and `..=`, arrays, vectors, and many other collections. The syntax is concise and safe: the compiler guarantees that access is always valid, eliminating out-of-bounds index errors that are common in traditional loops with manual indices.

## Code

```rust
// For — iteration over collections and ranges

fn main() {
    // Iterate over a range (1 up to 4, exclusive at 5)
    for i in 1..5 {
        println!("i = {}", i);
    }

    // Inclusive range with ..=
    for i in 1..=3 {
        println!("inclusive: {}", i);
    }

    // Iterate over an array
    let frutas = ["maçã", "banana", "laranja"];
    for fruta in &frutas {
        println!("fruit: {}", fruta);
    }

    // enumerate() provides index and value
    for (indice, fruta) in frutas.iter().enumerate() {
        println!("{}: {}", indice, fruta);
    }
}
```

## Explanation

- `for i in 1..5` — iterates with `i` taking the values 1, 2, 3, 4 (the upper bound `5` is **exclusive**).
- `1..=3` — **inclusive** range; `i` takes the values 1, 2, 3.
- `for fruta in &frutas` — iterates over references to the array elements; `&` avoids moving the values.
- `frutas.iter()` — creates an iterator over the array.
- `.enumerate()` — adapts the iterator to produce `(index, value)` pairs at each iteration.
- The destructuring `(indice, fruta)` extracts both components of the pair directly in the `for`.

## How to Run

```bash
cargo run
```
