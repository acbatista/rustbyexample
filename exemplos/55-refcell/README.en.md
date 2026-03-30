[🇧🇷 Português](README.md) | 🇺🇸 English

# 55 - RefCell

`RefCell<T>` implements the **interior mutability** pattern: it allows obtaining mutable references to data even through an immutable reference to the `RefCell`. The crucial difference is that borrowing rules are checked at **runtime** (not at compile time), causing a `panic` if violated. The `Rc<RefCell<T>>` pattern combines multiple owners with mutability, widely used in graph data structures and simulations.

## Code

```rust
// RefCell<T> — interior mutability

use std::cell::RefCell;
use std::rc::Rc;

// RefCell<T> allows mutation even through an immutable reference
// Borrowing rule checks happen at RUNTIME, not compile time

fn main() {
    // borrow() → Ref<T>; borrow_mut() → RefMut<T>
    let dado = RefCell::new(vec![1, 2, 3]);

    // Reading
    println!("data: {:?}", dado.borrow());

    // Mutation through an immutable reference to the RefCell
    dado.borrow_mut().push(4);
    println!("after push: {:?}", dado.borrow());

    // Common pattern: Rc<RefCell<T>> — multiple owners + mutability
    let compartilhado = Rc::new(RefCell::new(0));

    let clone1 = Rc::clone(&compartilhado);
    let clone2 = Rc::clone(&compartilhado);

    *clone1.borrow_mut() += 10;
    *clone2.borrow_mut() += 20;

    println!("shared value: {}", compartilhado.borrow());

    // WARNING: two simultaneous borrow_mut calls cause panic at runtime!
    // let _r1 = dado.borrow_mut();
    // let _r2 = dado.borrow_mut(); // panic!
}
```

## Explanation

- `RefCell::new(vec![...])` — wraps the vector in a `RefCell` that tracks borrows at runtime.
- `dado.borrow()` — returns `Ref<T>`, an immutable reference with a guard; borrowing rules are checked now.
- `dado.borrow_mut()` — returns `RefMut<T>`, a mutable reference with a guard; `panic` if any other borrow is already active.
- `dado.borrow_mut().push(4)` — modifies the vector even though `dado` is immutable (`let`, not `let mut`).
- `Rc<RefCell<T>>` — idiomatic pattern: `Rc` provides multiple owners and `RefCell` provides interior mutability.
- `*clone1.borrow_mut() += 10` — `*` dereferences the `RefMut<i32>` to access the `i32`.
- Two simultaneous `borrow_mut()` calls violate borrowing rules and cause a `panic` at runtime — unlike `Mutex` which blocks the thread.

## How to Run

```bash
cargo run
```
