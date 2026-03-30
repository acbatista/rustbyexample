[🇧🇷 Português](README.md) | 🇺🇸 English

# 33 - References

Slices are a special type of reference that point to a contiguous sequence of elements in memory without owning them. String slices (`&str`) reference part of a `String` or a literal, while array slices (`&[T]`) reference part of an array or vector. Using `&str` instead of `&String` in function parameters is the idiomatic Rust pattern, as it accepts both `String` and string literals.

## Code

```rust
// References — slices and references in detail

fn main() {
    // String slice: reference to part of a String
    let s = String::from("olá mundo");
    let ola = &s[0..3];   // "olá"
    let mundo = &s[4..9]; // "mundo"
    println!("{} {}", ola, mundo);

    // A function accepting &str works with both String and literals
    println!("first word: '{}'", primeira_palavra(&s));
    println!("first word: '{}'", primeira_palavra("Rust linguagem"));

    // Array slice
    let numeros = [1, 2, 3, 4, 5];
    let meio = &numeros[1..4];
    println!("middle: {:?}", meio);

    // References in structs (require lifetime — see example 34)
    // Dangling references are impossible in safe Rust
}

// &str accepts both String slices and string literals
fn primeira_palavra(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}
```

## Explanation

- `&s[0..3]` — slice of bytes 0, 1, 2 of the string; bounds must fall on valid UTF-8 character boundaries.
- `&s[4..9]` — slice of bytes 4 through 8 (upper bound exclusive).
- `fn primeira_palavra(s: &str) -> &str` — accepts both `&String` (via automatic coercion) and `&str` literals.
- `s.as_bytes()` — converts the string into a byte slice `&[u8]` for byte-by-byte search.
- `b' '` — byte literal of the space character; type `u8`.
- `&s[..i]` — slice from the beginning to index `i` (exclusive); returns the first word.
- `&numeros[1..4]` — array slice with elements at positions 1, 2, 3.

## How to Run

```bash
cargo run
```
