[🇧🇷 Português](README.md) | 🇺🇸 English

# 01 - Hello World

The "Hello World" program is the traditional starting point in any programming language. In Rust, every program begins with the `main` function, which is the mandatory entry point. Printing text to the screen is done with the `println!` macro, which formats and displays a line in the terminal followed by a newline.

## Code

```rust
// Hello World — the simplest Rust program

fn main() {
    // println! is a macro that prints text to the screen
    println!("Olá, mundo!");
}
```

## Explanation

- `fn main()` — defines the main function, the entry point of every executable Rust program.
- `println!("Olá, mundo!")` — `println!` is a **macro** (indicated by `!`), not a regular function. It prints the given text followed by a newline.
- Line comments start with `//` and are ignored by the compiler.

## How to Run

```bash
cargo run
```
