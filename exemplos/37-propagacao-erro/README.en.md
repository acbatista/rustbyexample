[🇧🇷 Português](README.md) | 🇺🇸 English

# 37 - Error Propagation

The `?` operator is Rust's idiomatic mechanism for propagating errors. When used on an expression that returns `Result` (or `Option`), it automatically extracts the value from `Ok` or immediately returns `Err` to the caller. For functions that can produce multiple error types, a custom error enum is defined with `From` implementations for each type, allowing `?` to convert errors automatically.

## Code

```rust
// Error Propagation with ? — simplifying error handling

use std::fs;
use std::io;
use std::num::ParseIntError;

// Custom error type combining multiple errors
#[derive(Debug)]
enum MeuErro {
    Io(io::Error),
    Parse(ParseIntError),
}

impl From<io::Error> for MeuErro {
    fn from(e: io::Error) -> MeuErro { MeuErro::Io(e) }
}

impl From<ParseIntError> for MeuErro {
    fn from(e: ParseIntError) -> MeuErro { MeuErro::Parse(e) }
}

// The ? operator automatically returns Err if the operation fails
fn ler_e_somar(path: &str) -> Result<i32, MeuErro> {
    let conteudo = fs::read_to_string(path)?; // propagates io::Error
    let numero: i32 = conteudo.trim().parse()?; // propagates ParseIntError
    Ok(numero + 1)
}

fn main() {
    match ler_e_somar("numero.txt") {
        Ok(n)  => println!("result: {}", n),
        Err(e) => println!("error: {:?}", e),
    }

    // Compact form with unwrap_or_else
    let r = ler_e_somar("inexistente.txt").unwrap_or_else(|_| -1);
    println!("with fallback: {}", r);
}
```

## Explanation

- `enum MeuErro { Io(...), Parse(...) }` — enum that unifies different error types into a single type.
- `impl From<io::Error> for MeuErro` — implementing `From` allows the `?` operator to automatically convert `io::Error` into `MeuErro`.
- `fs::read_to_string(path)?` — if it fails, converts the `io::Error` via `From` and returns `Err(MeuErro::Io(...))`.
- `conteudo.trim().parse()?` — if it fails, converts the `ParseIntError` via `From` and returns `Err(MeuErro::Parse(...))`.
- `Ok(numero + 1)` — if everything goes well, wraps the result in `Ok`.
- `unwrap_or_else(|_| -1)` — provides a default value on error, using a closure that ignores the error (`_`).

## How to Run

```bash
cargo run
```
