[🇧🇷 Português](README.md) | 🇺🇸 English

# 12 - Break and Continue

`break` and `continue` allow controlling flow within loops. `continue` skips to the next iteration without executing the rest of the body, while `break` exits the loop immediately. An exclusive Rust feature is **labels**: in nested loops, you can name the outer loop and use `break 'label` or `continue 'label` to act directly on it, without needing auxiliary flag variables.

## Code

```rust
// Break and Continue — iteration control

fn main() {
    // continue skips to the next iteration
    for i in 1..=10 {
        if i % 2 == 0 {
            continue; // skip even numbers
        }
        println!("odd: {}", i);
    }

    println!("---");

    // break exits the loop immediately
    for i in 1..=10 {
        if i == 5 {
            break;
        }
        println!("{}", i);
    }

    // Labels allow break/continue in nested loops
    'externo: for x in 0..3 {
        for y in 0..3 {
            if x == 1 && y == 1 {
                break 'externo; // exit the outer loop
            }
            println!("({}, {})", x, y);
        }
    }
}
```

## Explanation

- `continue` — discards the rest of the loop body and advances to the next iteration; here it skips even numbers.
- `break` — exits the loop immediately; in the second `for`, stops when `i == 5`.
- `'externo: for x in 0..3` — declares a label `'externo` for the outermost loop. Labels always start with `'`.
- `break 'externo` — directly exits the loop labeled `'externo`, breaking out of both loops at once.
- Without labels, a `break` inside the `for y` would only affect the inner loop.

## How to Run

```bash
cargo run
```
