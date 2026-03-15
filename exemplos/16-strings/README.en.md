[🇧🇷 Português](README.md) | 🇺🇸 English

# 16 - Strings

Rust has two main string types: `&str` (string slice), which is an immutable reference to text data stored somewhere (usually in the binary or on the stack), and `String`, which is an exclusively owned, mutable, heap-allocated string. Understanding the difference between the two is essential, especially because strings in Rust are always UTF-8 encoded.

## Code

```rust
// Strings — &str vs String

fn main() {
    // &str: string slice, immutable, stored in stack/code
    let saudacao: &str = "Olá";

    // String: heap-allocated type, mutable
    let mut nome = String::from("Mundo");

    // Concatenate with push_str and push
    nome.push_str("!!!");
    nome.push('?');

    println!("{}, {}", saudacao, nome);

    // Create String with format!
    let completo = format!("{}, {}!", saudacao, "Rust");
    println!("{}", completo);

    // Length in bytes and in chars
    let emoji = String::from("🦀");
    println!("bytes: {}", emoji.len());         // 4
    println!("chars: {}", emoji.chars().count()); // 1

    // Convert &str to String and back
    let s: String = "texto".to_string();
    let fatia: &str = &s;
    println!("String: {}, slice: {}", s, fatia);
}
```

## Explanation

- `&str` — reference to a UTF-8 byte sequence; fixed size, cannot grow. String literals like `"Olá"` have type `&str`.
- `String::from("Mundo")` — creates an owned heap `String` from a literal.
- `nome.push_str("!!!")` — appends a string slice to the end; `push('?')` appends a single `char`.
- `format!(...)` — macro that formats and returns a new `String`, without allocating an external buffer.
- `emoji.len()` — returns the length in **bytes** (the 🦀 emoji occupies 4 bytes in UTF-8).
- `emoji.chars().count()` — returns the number of **Unicode characters** (1 in this case).
- `"texto".to_string()` — converts a `&str` to `String`; `&s` does the reverse, creating a `&str`.

## How to Run

```bash
cargo run
```
