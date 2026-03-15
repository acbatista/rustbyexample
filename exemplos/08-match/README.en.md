[🇧🇷 Português](README.md) | 🇺🇸 English

# 08 - Match

`match` is Rust's pattern matching mechanism. It compares a value against a series of patterns and executes the code of the first one that matches. The compiler guarantees that all possible cases are covered (exhaustiveness), eliminating an entire class of bugs. Like `if`, `match` is also an expression and can return values.

## Code

```rust
// Match — pattern matching

fn main() {
    let numero = 3;

    // match compares a value against multiple patterns
    match numero {
        1 => println!("one"),
        2 => println!("two"),
        3 => println!("three"),
        // _ is the wildcard pattern (default)
        _ => println!("other"),
    }

    // match with ranges and multiple values
    let ponto = 85u32;
    let conceito = match ponto {
        90..=100 => "A",
        80..=89  => "B",
        70..=79  => "C",
        60..=69  => "D",
        _        => "F",
    };
    println!("Grade: {}", conceito);

    // match is also an expression
    let par_ou_impar = match numero % 2 {
        0 => "even",
        _ => "odd",
    };
    println!("{} is {}", numero, par_ou_impar);
}
```

## Explanation

- `match numero { ... }` — evaluates `numero` and compares with each pattern in order; executes the first match.
- `1 => println!("one")` — each match arm has the form `pattern => expression`.
- `_` — wildcard pattern that matches any value not covered by previous arms; equivalent to `default` in a `switch`.
- `90..=100` — inclusive range pattern; matches values between 90 and 100 inclusive.
- `let conceito = match ponto { ... }` — `match` returns the value of the executed arm, assigned to the variable.
- `85u32` — integer literal with the type annotated directly as a suffix.

## How to Run

```bash
cargo run
```
