[🇧🇷 Português](README.md) | 🇺🇸 English

# 17 - HashMap

`HashMap<K, V>` is a key-value collection with average O(1) access time. Unlike some ordered maps, iteration order over a `HashMap` is not guaranteed. The `.entry()` method is a powerful idiomatic pattern that allows inserting a value only if the key does not yet exist, or conditionally updating it — all in a single atomic and efficient operation.

## Code

```rust
// HashMap — key-value map

use std::collections::HashMap;

fn main() {
    // Create and insert
    let mut scores: HashMap<String, u32> = HashMap::new();
    scores.insert(String::from("Alice"), 100);
    scores.insert(String::from("Bob"), 85);

    // Access value (returns Option)
    if let Some(pontos) = scores.get("Alice") {
        println!("Alice: {}", pontos);
    }

    // entry().or_insert() inserts only if key doesn't exist
    scores.entry(String::from("Carol")).or_insert(70);
    scores.entry(String::from("Alice")).or_insert(0); // does not change Alice

    // Iterate (order not guaranteed)
    for (nome, pontos) in &scores {
        println!("{}: {}", nome, pontos);
    }

    // Update based on current value
    let texto = "ola mundo ola rust";
    let mut contagem: HashMap<&str, u32> = HashMap::new();
    for palavra in texto.split_whitespace() {
        let count = contagem.entry(palavra).or_insert(0);
        *count += 1;
    }
    println!("{:?}", contagem);
}
```

## Explanation

- `use std::collections::HashMap` — imports `HashMap` from the standard library's collections module.
- `scores.insert(key, value)` — inserts a pair; if the key already exists, replaces the previous value.
- `scores.get("Alice")` — returns `Option<&V>`; `Some(&100)` if it exists, `None` otherwise.
- `scores.entry(key).or_insert(value)` — if the key doesn't exist, inserts with the default value; otherwise does nothing. Returns a mutable reference to the value.
- `for (nome, pontos) in &scores` — iterate by reference over all pairs; order is non-deterministic.
- `*count += 1` — the `*` is needed to dereference the `&mut u32` returned by `or_insert`.

## How to Run

```bash
cargo run
```
