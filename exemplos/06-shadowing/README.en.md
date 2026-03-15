[🇧🇷 Português](README.md) | 🇺🇸 English

# 06 - Shadowing

Shadowing is the ability to re-declare a variable with the same name within the same scope or an inner scope, causing the new declaration to "hide" the previous one. Unlike `mut`, shadowing creates a completely new variable with each `let`, even allowing the type to change. When the inner scope ends, the original variable becomes visible again.

## Code

```rust
// Shadowing — re-declaring a variable with the same name

fn main() {
    let x = 5;

    // Shadowing: we create a new `x` that "hides" the previous one
    let x = x + 1;

    {
        // Inside this block, x is a third variable
        let x = x * 2;
        println!("x in inner block: {}", x); // 12
    }

    // Outside the block, x goes back to the outer scope value
    println!("x in outer scope: {}", x); // 6

    // Shadowing allows changing the variable's type
    let espacos = "   ";        // &str
    let espacos = espacos.len(); // usize
    println!("Number of spaces: {}", espacos);
}
```

## Explanation

- `let x = x + 1` — creates a **new** variable `x` initialized with the old value plus 1. The original `x` (5) is no longer accessible after this line.
- The block `{ let x = x * 2; ... }` creates a third `x` (12) visible only inside the braces.
- When the block `}` closes, the outer scope's `x` (6) becomes the active name again.
- `let espacos = espacos.len()` — shadowing allows `espacos` to change from `&str` to `usize`, something impossible with simple reassignment via `mut`.

## How to Run

```bash
cargo run
```
