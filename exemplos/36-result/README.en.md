[🇧🇷 Português](README.md) | 🇺🇸 English

# 36 - Result

`Result<T, E>` is Rust's type for operations that can fail with a recoverable error. It is an enum with two variants: `Ok(T)` for success with a value, and `Err(E)` for failure with error information. It is the foundation of idiomatic error handling in Rust — an alternative to exceptions in other languages. The compiler forces explicit handling of the error case, making code more robust.

## Code

```rust
// Result<T, E> — operations that can fail

use std::num::ParseIntError;

fn main() {
    // Result is Ok(value) or Err(error)
    let ok: Result<i32, &str> = Ok(42);
    let err: Result<i32, &str> = Err("something went wrong");

    // unwrap() — gets the value (panics if Err)
    println!("ok: {}", ok.unwrap());

    // unwrap_or() — default value if Err
    println!("err: {}", err.unwrap_or(-1));

    // map() / map_err() — transforms Ok or Err
    let dobrado = ok.map(|x| x * 2);
    println!("doubled: {:?}", dobrado);

    // Handling with match
    match parsear("42") {
        Ok(n)  => println!("parsed: {}", n),
        Err(e) => println!("error: {}", e),
    }

    match parsear("abc") {
        Ok(n)  => println!("parsed: {}", n),
        Err(e) => println!("error: {}", e),
    }
}

fn parsear(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse::<i32>()
}
```

## Explanation

- `Ok(42)` — success variant containing the value `42`.
- `Err("something went wrong")` — failure variant containing the error description.
- `ok.unwrap()` — extracts the value from `Ok`; **causes `panic`** if it is `Err`. Use in tests or when failure is impossible.
- `err.unwrap_or(-1)` — returns `-1` when `Err`; safe.
- `ok.map(|x| x * 2)` — transforms the value inside `Ok`; `Err` passes through unchanged.
- `match parsear("42") { Ok(n) => ..., Err(e) => ... }` — exhaustive and explicit handling of both cases.
- `s.trim().parse::<i32>()` — converts a string to an integer; returns `Result<i32, ParseIntError>`.

## How to Run

```bash
cargo run
```
