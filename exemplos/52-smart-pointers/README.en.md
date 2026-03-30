[🇧🇷 Português](README.md) | 🇺🇸 English

# 52 - Smart Pointers

Smart pointers are structures that behave like pointers but have additional metadata and capabilities. In Rust, they implement the `Deref` trait (for automatic dereferencing) and the `Drop` trait (for automatic cleanup when going out of scope). Implementing `Deref` allows the compiler to perform **deref coercion**: automatically converting `&MyType` to `&T` when needed, integrating the type into the rest of the language transparently.

## Code

```rust
// Smart Pointers — smart pointers in Rust

// Smart pointers implement Deref and Drop.
// The main ones are: Box<T>, Rc<T>, Arc<T>, RefCell<T>, Cell<T>

use std::ops::Deref;

// Implement a simple smart pointer
struct MeuBox<T>(T);

impl<T> MeuBox<T> {
    fn novo(x: T) -> MeuBox<T> {
        MeuBox(x)
    }
}

impl<T> Deref for MeuBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn main() {
    // Box<T>: heap allocation, single owner
    let b = Box::new(5);
    println!("b = {}", b); // automatic Deref

    // Our MeuBox with Deref
    let mb = MeuBox::novo(String::from("Rust"));
    println!("mb = {}", *mb); // explicit deref
    println!("length: {}", mb.len()); // automatic deref in methods

    // Drop is called automatically at end of scope
    println!("smart pointers are freed automatically");
}
```

## Explanation

- `impl Deref for MeuBox<T>` — implements the `Deref` trait; the compiler calls `deref()` automatically in many situations.
- `type Target = T` — associated type indicating the type to which `MeuBox<T>` dereferences.
- `fn deref(&self) -> &T { &self.0 }` — returns a reference to the inner value (first field of the tuple struct).
- `*mb` — explicit deref; the compiler transforms this into `*(mb.deref())`.
- `mb.len()` — automatic deref coercion: `MeuBox<String>` → `String` → the `len` method of `str` is called.
- `Drop` is implemented automatically to free memory; it can be implemented manually for custom cleanup logic.
- The main smart pointers are: `Box<T>` (heap, single owner), `Rc<T>` (multiple owners, single-thread), `Arc<T>` (multiple owners, multi-thread).

## How to Run

```bash
cargo run
```
