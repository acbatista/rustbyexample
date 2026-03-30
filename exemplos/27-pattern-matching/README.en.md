[🇧🇷 Português](README.md) | 🇺🇸 English

# 27 - Pattern Matching

Pattern matching in Rust goes far beyond basic `match`. Patterns can be used to destructure tuples, structs, and enums; combine multiple patterns with `|`; apply additional conditions with guards (`if`); and extract values concisely with `if let`. The compiler checks pattern exhaustiveness, guaranteeing that no case is silently ignored.

## Code

```rust
// Pattern Matching — advanced pattern matching

fn main() {
    // Tuple destructuring
    let ponto = (3, -2);
    match ponto {
        (0, 0) => println!("origin"),
        (x, 0) | (0, x) => println!("on axis: {}", x),
        (x, y) if x > 0 && y > 0 => println!("quadrant I: ({}, {})", x, y),
        (x, y) => println!("other: ({}, {})", x, y),
    }

    // Guards (additional conditions)
    let numero = 4;
    match numero {
        n if n < 0 => println!("negative: {}", n),
        0          => println!("zero"),
        n if n % 2 == 0 => println!("positive even: {}", n),
        n          => println!("positive odd: {}", n),
    }

    // if let — simplified match for one pattern
    let Some(valor) = Some(42) else { return; };
    println!("value: {}", valor);

    // Struct destructuring
    struct Ponto { x: i32, y: i32 }
    let p = Ponto { x: 5, y: 10 };
    let Ponto { x, y } = p;
    println!("x={}, y={}", x, y);
}
```

## Explanation

- `(x, 0) | (0, x)` — the `|` operator combines multiple patterns in the same arm.
- `(x, y) if x > 0 && y > 0` — guard: additional condition evaluated only if the main pattern matches.
- `(x, y) => ...` — generic capture pattern that binds both elements to variables `x` and `y`.
- `let Some(valor) = Some(42) else { return; }` — `let...else`: mandatory destructuring with an exit in the negative case (Rust 1.65+).
- `let Ponto { x, y } = p` — struct destructuring directly in a `let`; creates variables `x` and `y` with the field values.

## How to Run

```bash
cargo run
```
