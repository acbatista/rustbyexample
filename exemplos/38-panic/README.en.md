[🇧🇷 Português](README.md) | 🇺🇸 English

# 38 - Panic

`panic!` represents **unrecoverable** errors in Rust — situations that indicate a bug in the program, not an expected error condition. When a panic occurs, the program prints an error message, unwinds the stack, and terminates. For checking invariants in tests and assertions, `assert!` and `assert_eq!` are used. In rare situations, panics can be caught with `std::panic::catch_unwind`.

## Code

```rust
// Panic — unrecoverable errors

fn main() {
    // assert! panics if the condition is false
    let x = 2 + 2;
    assert!(x == 4, "math is broken!");

    // assert_eq! compares two values
    assert_eq!(x, 4);

    // unwrap() on None/Err causes panic
    let v: Vec<i32> = vec![1, 2, 3];
    // v[99]; // panic: index out of bounds

    // Catch a panic with std::panic::catch_unwind
    let resultado = std::panic::catch_unwind(|| {
        panic!("this is a controlled panic");
    });
    match resultado {
        Ok(_)  => println!("no panic"),
        Err(_) => println!("panic caught!"),
    }

    // direct panic! (commented out to not stop the program)
    // panic!("fatal error message");

    println!("program continues normally");
    let _ = v; // avoid unused variable warning
}
```

## Explanation

- `assert!(x == 4, "message")` — checks the condition; if false, fires `panic!` with the provided message.
- `assert_eq!(x, 4)` — compares two values with `==`; on failure, displays both values in the error message.
- `v[99]` — out-of-bounds access causes a `panic` at runtime (commented out to not interrupt the example).
- `std::panic::catch_unwind(|| { ... })` — catches a `panic!` inside the closure and returns `Result`; rare use, mainly in FFI and tests.
- `panic!("message")` — immediately fires a panic with the provided message.
- Unlike `Result`, panics are not expected for handleable errors — use `Result` for normal error flow.

## How to Run

```bash
cargo run
```
