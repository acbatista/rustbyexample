[🇧🇷 Português](README.md) | 🇺🇸 English

# 15 - Vectors

Vectors (`Vec<T>`) are dynamic arrays that grow and shrink at runtime, storing their elements on the heap. They are the most commonly used sequential collection in Rust. Index access with `[]` is fast but causes a `panic` if the index is out of bounds; the `.get()` method is the safe alternative as it returns `Option<&T>`.

## Code

```rust
// Vectors — dynamic arrays (heap-allocated)

fn main() {
    // Create an empty vector and add elements
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // Create with the vec! macro
    let mut frutas = vec!["maçã", "banana", "laranja"];

    // Access element (returns reference)
    println!("first: {}", v[0]);

    // get() returns Option<&T> — safer
    match v.get(10) {
        Some(val) => println!("value: {}", val),
        None      => println!("index out of range"),
    }

    // Remove last element
    frutas.pop();
    println!("fruits: {:?}", frutas);

    // Length and capacity
    println!("len={}, cap={}", v.len(), v.capacity());

    // Iterate
    for n in &v {
        print!("{} ", n);
    }
    println!();
}
```

## Explanation

- `Vec::new()` — creates an empty vector; the type `Vec<i32>` is necessary here because there are no elements for inference.
- `v.push(1)` — appends an element to the end; may trigger an internal memory reallocation.
- `vec!["maçã", "banana", "laranja"]` — convenience macro to create vectors with initial values.
- `v[0]` — direct index access; produces a `panic` if the index is invalid.
- `v.get(10)` — safe access; returns `Option<&T>` (no `panic`).
- `frutas.pop()` — removes and discards the last element.
- `v.len()` — number of stored elements; `v.capacity()` — internally allocated space (may be larger than `len`).
- `for n in &v` — iteration by reference; without `&`, the vector would be moved and could no longer be used.

## How to Run

```bash
cargo run
```
