[🇧🇷 Português](README.md) | 🇺🇸 English

# 32 - Borrowing

Borrowing allows using a value without taking its ownership, through references. The compiler enforces two rules at compile time: (1) there can be any number of simultaneous immutable references (`&T`); (2) there can be at most one mutable reference (`&mut T`) at a time, and no immutable ones at the same time. These rules eliminate data races at compile time.

## Code

```rust
// Borrowing — borrowing references

fn main() {
    let s = String::from("Rust");

    // Immutable borrowing: multiple simultaneous references are OK
    let r1 = &s;
    let r2 = &s;
    println!("r1: {}, r2: {}", r1, r2);

    // Mutable borrowing: only one mutable reference at a time
    let mut texto = String::from("Olá");
    {
        let r_mut = &mut texto;
        r_mut.push_str(", Rust!");
    } // r_mut goes out of scope here
    println!("{}", texto);

    // Rule: cannot have mutable and immutable refs at the same time
    // let r_imut = &texto;
    // let r_mut2 = &mut texto; // ERROR!

    // Functions with borrowing
    let tam = calcular_tamanho(&texto);
    println!("'{}' has {} bytes", texto, tam);
}

fn calcular_tamanho(s: &String) -> usize {
    s.len() // s is automatically returned at end of function
}
```

## Explanation

- `let r1 = &s` — creates an immutable reference; `s` remains the owner; multiple simultaneous immutable references are allowed.
- `let r_mut = &mut texto` — mutable reference; while `r_mut` exists, no other reference to `texto` can exist.
- The `{ ... }` block limits the scope of `r_mut`; when `}` closes, the reference is released and `texto` can be used again.
- `r_mut.push_str(", Rust!")` — modifies the original string through the mutable reference.
- `calcular_tamanho(&texto)` — borrows `texto` to the function; after return, `texto` can still be used.
- `fn calcular_tamanho(s: &String) -> usize` — receives a reference; Rust releases the borrow automatically at the end of the function.

## How to Run

```bash
cargo run
```
