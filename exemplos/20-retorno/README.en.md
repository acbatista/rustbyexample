[🇧🇷 Português](README.md) | 🇺🇸 English

# 20 - Return Values

Rust offers two ways to return values from a function: implicit return (last expression without a semicolon) and explicit return with the `return` keyword. Besides primitive types, functions can return tuples for multiple values, or `Option<T>` to indicate that the result may not exist, making the absence of a value explicit and forcing the caller to handle it.

## Code

```rust
// Return Values — how functions return data

fn main() {
    // Implicit return: last expression without semicolon
    println!("square of 4: {}", quadrado(4));

    // Explicit return with `return`
    println!("factorial of 5: {}", fatorial(5));

    // Return a tuple
    let (q, r) = dividir(17, 5);
    println!("17 / 5 = {} remainder {}", q, r);

    // Return Option
    match raiz_quadrada(-4.0) {
        Some(r) => println!("root: {}", r),
        None    => println!("square root of a negative number is undefined"),
    }
}

fn quadrado(x: i32) -> i32 {
    x * x // no semicolon: this is the return value
}

fn fatorial(n: u64) -> u64 {
    if n == 0 { return 1; } // explicit return
    n * fatorial(n - 1)
}

fn dividir(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b) // return tuple
}

fn raiz_quadrada(x: f64) -> Option<f64> {
    if x < 0.0 { None } else { Some(x.sqrt()) }
}
```

## Explanation

- `x * x` without `;` — implicit return: the expression is the function's return value.
- `return 1;` — early explicit return; useful for early exits under special conditions.
- `-> (i32, i32)` — function that returns a tuple with quotient and remainder.
- `-> Option<f64>` — return that can be `Some(value)` or `None`; forces the caller to handle the absence case.
- `x.sqrt()` — floating-point method that computes the square root.
- `let (q, r) = dividir(17, 5)` — destructuring of the returned tuple.

## How to Run

```bash
cargo run
```
