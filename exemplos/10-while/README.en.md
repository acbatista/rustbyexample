[🇧🇷 Português](README.md) | 🇺🇸 English

# 10 - While

`while` is a loop that evaluates a condition before each iteration and keeps executing as long as it is true. Rust also offers `while let`, which combines the loop with pattern destructuring: the loop continues as long as the pattern matches successfully, and stops automatically when the pattern no longer matches (for example, when a stack becomes empty).

## Code

```rust
// While — loop with entry condition

fn main() {
    let mut numero = 3;

    // Executes while the condition is true
    while numero != 0 {
        println!("{}!", numero);
        numero -= 1;
    }
    println!("LAUNCH!");

    // while let: combines while with pattern matching
    let mut pilha = vec![1, 2, 3];
    while let Some(topo) = pilha.pop() {
        println!("top: {}", topo);
    }
}
```

## Explanation

- `while numero != 0 { ... }` — checks the condition before each iteration; when `numero` reaches 0 the loop ends.
- `numero -= 1` — decrements `numero` by 1 on each iteration (compound subtraction-assignment operator).
- `vec![1, 2, 3]` — creates a dynamic vector with the given elements.
- `pilha.pop()` — removes and returns the last element of the vector as `Some(value)`, or `None` if empty.
- `while let Some(topo) = pilha.pop()` — continues while `pop()` returns `Some`; when the vector empties and `pop()` returns `None`, the pattern fails to match and the loop stops.

## How to Run

```bash
cargo run
```
