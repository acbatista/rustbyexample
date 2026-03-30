[🇧🇷 Português](README.md) | 🇺🇸 English

# 43 - Arc

`Arc<T>` (Atomic Reference Counting) is the thread-safe equivalent of `Rc<T>`. It allows multiple threads to share ownership of the same immutable data. The reference count is incremented and decremented atomically, ensuring safety without locks. When the last reference goes out of scope, the value is dropped. For mutable data shared between threads, use `Arc<Mutex<T>>`.

## Code

```rust
// Arc — Atomic Reference Counting for threads

use std::sync::Arc;
use std::thread;

fn main() {
    // Arc allows multiple owners across threads
    // (Rc is not thread-safe; Arc is)
    let dados = Arc::new(vec![1, 2, 3, 4, 5]);
    let mut handles = vec![];

    for i in 0..3 {
        // clone() increments the reference count
        let dados_clone = Arc::clone(&dados);
        let h = thread::spawn(move || {
            println!("thread {}: sum={}", i,
                dados_clone.iter().sum::<i32>());
        });
        handles.push(h);
    }

    for h in handles {
        h.join().unwrap();
    }

    // The Arc is dropped when the last clone goes out of scope
    println!("original data: {:?}", dados);
    println!("strong count: {}", Arc::strong_count(&dados));
}
```

## Explanation

- `Arc::new(vec![...])` — places the vector on the heap and wraps it in an atomic reference counter.
- `Arc::clone(&dados)` — creates a new `Arc` pointer to the same data; increments the reference counter atomically. Does not copy the data.
- `move ||` — the closure captures `dados_clone` by value (move), transferring the `Arc` into the thread.
- `dados_clone.iter().sum::<i32>()` — accesses the vector read-only through the `Arc`; simultaneous reads by multiple threads are safe.
- `Arc::strong_count(&dados)` — returns the current number of live `Arc` clones; after all threads finish, it should be 1.
- `Rc<T>` does not implement `Send` and `Sync`, so it cannot be used across threads; `Arc<T>` does.

## How to Run

```bash
cargo run
```
