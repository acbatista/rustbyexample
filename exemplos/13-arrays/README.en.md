[🇧🇷 Português](README.md) | 🇺🇸 English

# 13 - Arrays

Arrays in Rust are fixed-size, homogeneous collections allocated on the stack. The size is part of the type: `[i32; 5]` and `[i32; 10]` are distinct, incompatible types. Because they are stored on the stack and implement the `Copy` trait, arrays of copyable types are automatically copied by assignment, without needing `.clone()`.

## Code

```rust
// Arrays — fixed-size collections of a single type

fn main() {
    // Array with annotated type and size: [type; size]
    let numeros: [i32; 5] = [1, 2, 3, 4, 5];

    // Access elements by index
    println!("first: {}", numeros[0]);
    println!("last: {}", numeros[4]);

    // Array length
    println!("length: {}", numeros.len());

    // Initialize with the same value
    let zeros = [0; 10]; // ten zeros
    println!("zeros: {:?}", zeros);

    // Iterate
    for n in &numeros {
        print!("{} ", n);
    }
    println!();

    // Arrays are copied by value (stack-allocated)
    let copia = numeros;
    println!("copy: {:?}", copia);
}
```

## Explanation

- `[i32; 5]` — array type: elements of type `i32` and fixed size of 5.
- `numeros[0]` — index access; out-of-bounds indices cause a `panic` at runtime.
- `numeros.len()` — returns the number of elements; for arrays, it is always the declared size.
- `[0; 10]` — repeat initialization syntax: creates an array of 10 elements all equal to `0`.
- `{:?}` — debug format, useful for printing arrays and other collections directly.
- `for n in &numeros` — iterates by reference to avoid moving the array; `print!` (without `ln`) does not add a newline.
- `let copia = numeros` — because `i32` implements `Copy`, the entire array structure is automatically copied.

## How to Run

```bash
cargo run
```
