[🇧🇷 Português](README.md) | 🇺🇸 English

# 56 - Unsafe Rust

The `unsafe` block in Rust enables five capabilities that the compiler cannot statically verify: dereferencing raw pointers, calling `unsafe` functions, implementing `unsafe` traits, accessing or modifying mutable statics, and accessing union fields. `unsafe` does not disable the compiler's normal checks — it merely grants permission for those five specific operations. Best practice is to encapsulate `unsafe` code in safe abstractions.

## Code

```rust
// Unsafe Rust — operations the compiler cannot verify

fn main() {
    // unsafe enables 5 superpowers:
    // 1. Dereference raw pointers
    // 2. Call unsafe functions
    // 3. Implement unsafe traits
    // 4. Access/modify mutable statics
    // 5. Access union fields

    // 1. Raw pointers: *const T and *mut T
    let x = 5;
    let ptr_const: *const i32 = &x;
    let mut y = 10;
    let ptr_mut: *mut i32 = &mut y;

    unsafe {
        println!("*ptr_const = {}", *ptr_const);
        *ptr_mut = 20;
        println!("*ptr_mut = {}", *ptr_mut);
    }

    // 2. Unsafe function
    unsafe {
        println!("abs(-5) via C: {}", abs(-5));
    }

    // 3. Split a slice "safely" (but unsafe internally)
    let v = [1, 2, 3, 4, 5, 6];
    let (esquerda, direita) = dividir_ao_meio(&v);
    println!("left: {:?}, right: {:?}", esquerda, direita);
}

// External function (FFI — Foreign Function Interface)
extern "C" {
    fn abs(x: i32) -> i32;
}

// Encapsulating unsafe in a safe abstraction
fn dividir_ao_meio(s: &[i32]) -> (&[i32], &[i32]) {
    let meio = s.len() / 2;
    (&s[..meio], &s[meio..])
}
```

## Explanation

- `*const i32` and `*mut i32` — raw pointers; can be null, dangling, or misaligned; no safety guarantees.
- `unsafe { *ptr_const }` — dereferencing a raw pointer requires an `unsafe` block; the programmer assumes responsibility for validity.
- `*ptr_mut = 20` — write via mutable raw pointer inside `unsafe`.
- `extern "C" { fn abs(x: i32) -> i32; }` — declares a C library function for use via FFI (Foreign Function Interface).
- External functions are always `unsafe` because Rust cannot verify their implementation.
- `fn dividir_ao_meio` — safe public interface that internally uses only safe slice operations; the idiomatic way to expose functionality that internally could be `unsafe`.

## How to Run

```bash
cargo run
```
