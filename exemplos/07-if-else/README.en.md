[🇧🇷 Português](README.md) | 🇺🇸 English

# 07 - If / Else

`if`/`else` is the most basic conditional control flow structure in Rust. An important characteristic is that the condition must be strictly of type `bool` — Rust does not perform implicit conversions from other types, such as integers, to boolean. Additionally, in Rust `if` is an **expression**, meaning it can return a value and be used directly on the right-hand side of an assignment.

## Code

```rust
// If / Else — conditional control flow

fn main() {
    let numero = 7;

    // Condition must be a bool (no implicit conversion)
    if numero < 5 {
        println!("less than 5");
    } else if numero == 5 {
        println!("equal to 5");
    } else {
        println!("greater than 5");
    }

    // if is an expression: can return a value
    let descricao = if numero % 2 == 0 { "even" } else { "odd" };
    println!("{} is {}", numero, descricao);
}
```

## Explanation

- `if numero < 5 { ... }` — evaluates the condition; if `true`, executes the block. No parentheses around the condition (unlike C/Java).
- `else if` — chains additional conditions checked in order.
- `else` — block executed when no previous condition is true.
- `let descricao = if ... { "even" } else { "odd" }` — `if` as an expression: both branches must return values of the **same type**; the result is assigned to the variable.
- The `%` operator computes the remainder of integer division.

## How to Run

```bash
cargo run
```
