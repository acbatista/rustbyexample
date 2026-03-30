[🇧🇷 Português](README.md) | 🇺🇸 English

# 34 - Lifetimes

Lifetimes are annotations that tell the compiler how long a reference is valid, preventing dangling pointers. In most cases, the compiler infers lifetimes automatically (elision rules). Explicit annotations with `'a` are necessary when the compiler cannot determine on its own which input reference determines the lifetime of the output reference.

## Code

```rust
// Lifetimes — the lifetime of references

fn main() {
    // The compiler needs to know that the returned reference
    // lives at least as long as the parameters
    let s1 = String::from("long string");
    let resultado;
    {
        let s2 = String::from("xyz");
        resultado = maior(&s1, &s2);
        println!("larger: {}", resultado);
    }

    // Struct with lifetime: the reference must outlive the struct
    let novel = String::from("Era uma vez. Um dia...");
    let primeira_frase;
    {
        let i = novel.find('.').unwrap_or(novel.len());
        primeira_frase = &novel[..i];
    }
    println!("first sentence: {}", primeira_frase);
}

// 'a indicates the return lives at least as long as the shorter of the parameters
fn maior<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

## Explanation

- `fn maior<'a>(x: &'a str, y: &'a str) -> &'a str` — the lifetime parameter `'a` indicates the return will live at least as long as the shorter of the two input references.
- Without the `'a` annotation, the compiler would not know which parameter (`x` or `y`) the return is tied to.
- `resultado = maior(&s1, &s2)` — the compiler verifies that `resultado` is not used after `s2` goes out of scope.
- `novel.find('.')` — searches for the index of the first `.`; returns `Option<usize>`.
- `unwrap_or(novel.len())` — if no period is found, uses the total length as the index.
- Lifetimes are checked at compile time; there is no runtime cost.

## How to Run

```bash
cargo run
```
