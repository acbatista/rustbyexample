[🇧🇷 Português](README.md) | 🇺🇸 English

# 18 - Functions

Functions are reusable blocks of code defined with the `fn` keyword. In Rust, the types of all parameters and the return value must be declared explicitly — there is no type inference in function signatures. A distinctive feature is **implicit return**: the last expression in a function (without a semicolon) is automatically its return value.

## Code

```rust
// Functions — definition and calling

fn main() {
    // Call a simple function
    saudacao();

    // Functions can be defined after use
    let resultado = soma(3, 4);
    println!("3 + 4 = {}", resultado);
}

// Function with no return (implicitly returns ())
fn saudacao() {
    println!("Hello from the saudacao function!");
}

// Parameters with required types; -> type for return
fn soma(a: i32, b: i32) -> i32 {
    // The last expression without ; is the return value
    a + b
}
```

## Explanation

- `fn saudacao()` — defines a function with no parameters and no explicit return (implicitly returns `()`).
- `fn soma(a: i32, b: i32) -> i32` — function with two integer parameters and an integer return; types are required in the signature.
- `a + b` — last expression in the body without `;`; it is the implicit return value.
- Functions can be called before they are defined in the file — Rust does not require declaration order.
- `let resultado = soma(3, 4)` — the value returned by the function is captured in a variable.

## How to Run

```bash
cargo run
```
