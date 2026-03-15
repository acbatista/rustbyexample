[🇧🇷 Português](README.md) | 🇺🇸 English

# 23 - Recursion

Recursion is the technique of a function calling itself to solve a problem by dividing it into smaller cases. Every recursive function needs a **base case** (stopping condition) and a **recursive case**. In Rust, recursion works normally, but it is important to note that Rust does not automatically optimize tail calls (no tail call optimization), so very deep recursions can cause a stack overflow.

## Code

```rust
// Recursion — functions that call themselves

fn main() {
    // Recursive factorial
    println!("fatorial(6) = {}", fatorial(6));

    // Recursive Fibonacci
    println!("fibonacci(10) = {}", fibonacci(10));

    // Countdown
    contagem_regressiva(5);
}

fn fatorial(n: u64) -> u64 {
    // Base case: factorial(0) = 1
    if n == 0 {
        1
    } else {
        // Recursive case
        n * fatorial(n - 1)
    }
}

fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,         // F(0) = 0
        1 => 1,         // F(1) = 1
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn contagem_regressiva(n: u32) {
    if n == 0 {
        println!("Fire!");
        return;
    }
    println!("{}...", n);
    contagem_regressiva(n - 1);
}
```

## Explanation

- `fatorial(n: u64)` — uses `u64` to support larger numbers; the base case `n == 0` returns 1 directly.
- `n * fatorial(n - 1)` — recursive case: multiplies `n` by the factorial of its predecessor.
- `fibonacci` uses `match` to define the two base cases (`0` and `1`) and the recursive case cleanly.
- `fibonacci(n - 1) + fibonacci(n - 2)` — direct but exponentially inefficient implementation; serves to illustrate recursion.
- `contagem_regressiva` — demonstrates recursion with an explicit `return` in the base case and a recursive call at the end.

## How to Run

```bash
cargo run
```
