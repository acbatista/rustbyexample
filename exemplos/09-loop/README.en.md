[🇧🇷 Português](README.md) | 🇺🇸 English

# 09 - Loop

`loop` creates an infinite loop that only terminates when a `break` is explicitly encountered. It is the most direct form of repetition in Rust when the number of iterations is not known in advance. A powerful feature is that `break` can carry a return value, turning `loop` into an expression that produces a result.

## Code

```rust
// Loop — infinite loop with explicit exit

fn main() {
    let mut contador = 0;

    // `loop` creates an infinite loop
    loop {
        contador += 1;
        println!("counter: {}", contador);

        if contador == 3 {
            break; // exit the loop
        }
    }

    // loop can return a value via break
    let resultado = loop {
        contador += 1;
        if contador == 6 {
            break contador * 2; // return the value
        }
    };
    println!("loop result: {}", resultado); // 12
}
```

## Explanation

- `loop { ... }` — executes the block indefinitely until a `break` is found.
- `contador += 1` — compound addition-assignment operator; equivalent to `contador = contador + 1`.
- `break` — exits the loop and continues execution after the `loop`.
- `break contador * 2` — `break` with a value: the entire loop evaluates to that value, captured in `resultado`.
- When `contador` reaches 6, `break contador * 2` returns 12 (6 × 2), which is printed at the end.

## How to Run

```bash
cargo run
```
