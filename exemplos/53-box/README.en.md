[🇧🇷 Português](README.md) | 🇺🇸 English

# 53 - Box

`Box<T>` is the simplest smart pointer: it allocates a value on the heap and provides a single owner. It is indispensable in two scenarios: **recursive types** (such as linked lists and trees), whose size would be infinite without indirection; and **trait objects** (`Box<dyn Trait>`), which allow storing values of different types in the same collection through dynamic polymorphism (runtime dispatch).

## Code

```rust
// Box<T> — heap allocation with single owner

// Main uses of Box:
// 1. Recursive types (unknown size at compile time)
// 2. Trait objects (dyn Trait)
// 3. Transfer ownership of large data without copying

// Recursive type with Box: linked list
#[derive(Debug)]
enum Lista {
    Cons(i32, Box<Lista>),
    Nil,
}

// Trait object: runtime polymorphism
trait Animal {
    fn falar(&self);
}

struct Cachorro;
struct Gato;

impl Animal for Cachorro { fn falar(&self) { println!("Woof!"); } }
impl Animal for Gato     { fn falar(&self) { println!("Meow!"); } }

fn main() {
    // Recursive linked list
    let lista = Lista::Cons(1,
        Box::new(Lista::Cons(2,
            Box::new(Lista::Cons(3,
                Box::new(Lista::Nil))))));
    println!("{:?}", lista);

    // Vec of trait objects (different types, same trait)
    let animais: Vec<Box<dyn Animal>> = vec![
        Box::new(Cachorro),
        Box::new(Gato),
        Box::new(Cachorro),
    ];
    for a in &animais {
        a.falar();
    }
}
```

## Explanation

- `enum Lista { Cons(i32, Box<Lista>), Nil }` — without the `Box`, the compiler cannot calculate the size of `Lista` (it would be recursively infinite); the `Box` breaks the recursion with a fixed-size pointer.
- `Box::new(Lista::Cons(...))` — allocates the next list node on the heap.
- `trait Animal { fn falar(&self); }` — trait defining the common behavior.
- `Vec<Box<dyn Animal>>` — vector of trait objects; `dyn Animal` is a dynamic type that can be any type implementing `Animal`.
- `Box<dyn Animal>` — necessary because `dyn Animal` has no known size at compile time; `Box` provides the indirection.
- `a.falar()` — dynamic dispatch: the correct method is called via vtable at runtime.

## How to Run

```bash
cargo run
```
