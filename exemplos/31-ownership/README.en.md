[🇧🇷 Português](README.md) | 🇺🇸 English

# 31 - Ownership

Ownership is the central mechanism that makes Rust safe without a garbage collector. The three fundamental rules are: (1) each value has exactly one owner; (2) when the owner goes out of scope, the value is dropped; (3) when assigning a heap value to another variable, ownership is **moved** — the original variable becomes invalid. Types that implement the `Copy` trait (like integers) are copied instead of moved.

## Code

```rust
// Ownership — Rust's ownership system

fn main() {
    // Each value has exactly one owner
    let s1 = String::from("olá"); // s1 is the owner

    // Move: s1 loses ownership when assigned to s2
    let s2 = s1;
    // println!("{}", s1); // ERROR: s1 was moved!
    println!("s2: {}", s2);

    // Copy types (stack) are copied automatically
    let x = 5;
    let y = x; // x is still valid (i32 implements Copy)
    println!("x={}, y={}", x, y);

    // Clone: explicit deep copy (heap)
    let s3 = String::from("mundo");
    let s4 = s3.clone();
    println!("s3={}, s4={}", s3, s4);

    // Ownership in functions: value is moved when passed
    let s5 = String::from("texto");
    tomar_propriedade(s5);
    // println!("{}", s5); // ERROR: s5 was moved into the function

    // To keep ownership, return the value
    let s6 = String::from("devolver");
    let s7 = devolver(s6);
    println!("s7: {}", s7);
}

fn tomar_propriedade(s: String) {
    println!("inside function: {}", s);
} // s is dropped here

fn devolver(s: String) -> String {
    s // returns ownership to the caller
}
```

## Explanation

- `let s2 = s1` — moves the `String`: `s1` is invalidated; trying to use it afterwards results in a compile error.
- `let y = x` — `i32` implements `Copy`; a bitwise copy is made; `x` remains valid.
- `s3.clone()` — explicit deep copy on the heap; both `s3` and `s4` are independent owners.
- `tomar_propriedade(s5)` — the `String` is moved into the function and dropped when the function ends.
- `fn devolver(s: String) -> String { s }` — transfers ownership back to the caller by returning the value.
- The compiler tracks ownership at compile time, with no runtime overhead.

## How to Run

```bash
cargo run
```
