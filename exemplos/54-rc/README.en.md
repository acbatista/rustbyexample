[🇧🇷 Português](README.md) | 🇺🇸 English

# 54 - Rc

`Rc<T>` (Reference Counting) allows the same value to have **multiple owners** within a single thread. Each `Rc::clone` increments a reference counter, and each time a clone goes out of scope the counter is decremented; when it reaches zero, the value is dropped. `Rc<T>` is ideal for data structures such as graphs and trees where a node can be referenced by multiple parents. For use across threads, use `Arc<T>`.

## Code

```rust
// Rc<T> — Reference Counting for multiple owners (single-thread)

use std::rc::Rc;

#[derive(Debug)]
struct No {
    valor: i32,
    filhos: Vec<Rc<No>>,
}

fn main() {
    // Rc allows multiple owners in the same thread
    let a = Rc::new(5);
    let b = Rc::clone(&a); // increments counter, does not copy data
    let c = Rc::clone(&a);

    println!("a={}, b={}, c={}", a, b, c);
    println!("strong count: {}", Rc::strong_count(&a)); // 3

    {
        let _d = Rc::clone(&a);
        println!("with _d: {}", Rc::strong_count(&a)); // 4
    }
    println!("without _d: {}", Rc::strong_count(&a)); // 3

    // Share a node between multiple parents (graph/tree)
    let filho = Rc::new(No { valor: 1, filhos: vec![] });
    let pai1 = Rc::new(No { valor: 10, filhos: vec![Rc::clone(&filho)] });
    let pai2 = Rc::new(No { valor: 20, filhos: vec![Rc::clone(&filho)] });

    println!("filho has {} owners", Rc::strong_count(&filho));
    println!("pai1: {:?}", pai1.valor);
    println!("pai2: {:?}", pai2.valor);
}
```

## Explanation

- `Rc::new(5)` — places the value `5` on the heap wrapped in a reference counter.
- `Rc::clone(&a)` — creates a new pointer to the **same data**; increments the reference counter. Does not copy the data.
- `Rc::strong_count(&a)` — returns the current number of live `Rc` clones pointing to the same data.
- When `_d` exits the `{ }` block, the counter goes back from 4 to 3.
- `Vec<Rc<No>>` — the child can be shared by `pai1` and `pai2` without copying, thanks to `Rc`.
- `Rc<T>` is not `Send` nor `Sync`: **cannot be used across threads**. Use `Arc<T>` for that.
- `Rc` uses **non-atomic** reference counting, making it more efficient than `Arc` in single-thread code.

## How to Run

```bash
cargo run
```
