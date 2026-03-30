[🇧🇷 Português](README.md) | 🇺🇸 English

# 35 - Option

`Option<T>` is Rust's type for representing the possible absence of a value, replacing the concept of `null` from other languages in a safe way. It is an enum with two variants: `Some(T)` when a value is present, and `None` when it is not. The compiler forces the programmer to handle both cases, eliminating null reference errors at compile time. The `?` operator automatically propagates `None` in functions that return `Option`.

## Code

```rust
// Option<T> — a value that may or may not exist

fn main() {
    // Option is Some(value) or None
    let presente: Option<i32> = Some(42);
    let ausente: Option<i32> = None;

    // unwrap() — gets the value (panics if None)
    println!("present: {}", presente.unwrap());

    // unwrap_or() — default value if None
    println!("absent: {}", ausente.unwrap_or(0));

    // map() — transforms the inner value if Some
    let dobrado = presente.map(|x| x * 2);
    println!("doubled: {:?}", dobrado);

    // if let — extracts the value if Some
    if let Some(v) = presente {
        println!("value: {}", v);
    }

    // ? in Option context
    println!("{:?}", achar_primeiro_par(&[1, 3, 5, 4, 7]));
    println!("{:?}", achar_primeiro_par(&[1, 3, 5]));
}

fn primeiro_par(nums: &[i32]) -> Option<i32> {
    nums.iter().find(|&&x| x % 2 == 0).copied()
}

fn achar_primeiro_par(nums: &[i32]) -> Option<String> {
    let par = primeiro_par(nums)?; // returns None if not found
    Some(format!("first even: {}", par))
}
```

## Explanation

- `Some(42)` — wraps the value `42`; `None` represents absence.
- `presente.unwrap()` — extracts the value from `Some`; **causes `panic`** if it is `None`. Use with care.
- `ausente.unwrap_or(0)` — returns `0` when `None`; safe.
- `presente.map(|x| x * 2)` — applies the closure only if `Some`, returning `Some(84)`; `None` passes through unchanged.
- `if let Some(v) = presente` — conditional destructuring: the block only executes if it is `Some`.
- `primeiro_par(nums)?` — the `?` operator propagates `None` to the caller immediately; eliminates verbose `match`.
- `.find(|&&x| x % 2 == 0).copied()` — `find` returns `Option<&i32>`; `.copied()` converts to `Option<i32>`.

## How to Run

```bash
cargo run
```
