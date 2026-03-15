[🇧🇷 Português](README.md) | 🇺🇸 English

# 05 - Constants

Constants in Rust are values that never change and exist for the entire duration of the program. Unlike variables, the type of a constant must always be explicitly annotated and its value must be determinable at compile time. There is also `static`, similar to `const`, but with a fixed memory address and a lifetime equal to the program's.

## Code

```rust
// Constants — values fixed at compile time

// Constants are declared with `const`, outside or inside functions
// The type must always be explicitly annotated
const MAX_PONTOS: u32 = 100_000;
const PI: f64 = 3.14159265358979;

fn main() {
    println!("Maximum points: {}", MAX_PONTOS);
    println!("PI ≈ {}", PI);

    // Difference between const and static:
    // `static` has a fixed memory address
    static VERSAO: &str = "1.0.0";
    println!("Version: {}", VERSAO);
}
```

## Explanation

- `const MAX_PONTOS: u32 = 100_000` — declares a global constant. The `_` in `100_000` is a visual thousands separator, ignored by the compiler.
- `const PI: f64 = 3.14159265358979` — floating-point constant; the `: f64` annotation is required.
- Constants with `const` can be inlined by the compiler at each point of use.
- `static VERSAO: &str = "1.0.0"` — static variable with a unique, fixed memory address for the entire program execution; useful when address identity matters.
- By convention, constant and static names use `UPPER_SNAKE_CASE`.

## How to Run

```bash
cargo run
```
