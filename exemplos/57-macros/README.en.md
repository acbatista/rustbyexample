[🇧🇷 Português](README.md) | 🇺🇸 English

# 57 - Macros

Macros in Rust are metaprogramming tools that generate code at compile time. Declarative macros (`macro_rules!`) define patterns of syntactic transformation — similar to pattern matching on code tokens. They allow creating DSLs, eliminating repetitive code, and implementing features that regular functions cannot (such as a variable number of arguments). Procedural macros (`#[derive]`, `#[tokio::main]`) are even more powerful, but require a separate crate.

## Code

```rust
// Macros — metaprogramming in Rust

// Declarative macro with macro_rules!
macro_rules! dizer_ola {
    // Pattern with no argument
    () => {
        println!("Hello, world!");
    };
    // Pattern with one identifier
    ($nome:expr) => {
        println!("Hello, {}!", $nome);
    };
}

// Variadic macro (variable number of arguments)
macro_rules! criar_vec {
    ($($x:expr),*) => {
        {
            let mut v = Vec::new();
            $(v.push($x);)*
            v
        }
    };
}

// Macro that generates repetitive code
macro_rules! impl_display_simples {
    ($tipo:ty) => {
        impl std::fmt::Display for $tipo {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "{:?}", self)
            }
        }
    };
}

#[derive(Debug)]
struct Ponto { x: i32, y: i32 }

impl_display_simples!(Ponto);

fn main() {
    dizer_ola!();
    dizer_ola!("Rust");

    let v = criar_vec![1, 2, 3, 4, 5];
    println!("v: {:?}", v);

    // Important built-in macros
    println!("line: {}", line!());       // line number
    println!("file: {}", file!());       // file name
    println!("column: {}", column!());   // column

    let p = Ponto { x: 3, y: 7 };
    println!("point: {}", p);            // uses our impl_display_simples! macro

    // dbg! prints the expression and value (useful for debugging)
    let a = dbg!(2 + 3);
    println!("a = {}", a);
}
```

## Explanation

- `macro_rules! dizer_ola { ... }` — defines a declarative macro with multiple arms (patterns).
- `() => { ... }` — arm with no arguments; `($nome:expr) => { ... }` — arm that captures an expression.
- `$nome:expr` — capture fragment: `:expr` indicates that `$nome` must be a valid Rust expression.
- `$($x:expr),*` — variadic pattern: captures zero or more comma-separated expressions.
- `$(v.push($x);)*` — expansion of the variadic pattern: repeats the block for each captured item.
- `impl_display_simples!(Ponto)` — automatically generates the `Display` implementation for `Ponto`, eliminating repetitive code.
- `line!()`, `file!()`, `column!()` — built-in macros that expand to source code metadata at compile time.
- `dbg!(expr)` — prints the file, line, expression, and value to `stderr`; returns the value so it does not interrupt the flow.

## How to Run

```bash
cargo run
```
