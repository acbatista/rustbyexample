[🇧🇷 Português](README.md) | 🇺🇸 English

# 42 - Mutex

`Mutex<T>` (mutual exclusion) ensures that only one thread at a time can access the protected data. To read or modify the value, a thread must acquire the lock with `.lock()`, which blocks until the lock is available. The lock is released automatically when the `MutexGuard` goes out of scope — no explicit call needed. To share a `Mutex` among multiple threads, combine it with `Arc<T>`.

## Code

```rust
// Mutex — mutual exclusion for safe data access

use std::sync::Mutex;
use std::thread;

fn main() {
    // Mutex<T> guarantees exclusive access
    let contador = Mutex::new(0);

    // lock() blocks until access is obtained, returns MutexGuard
    {
        let mut c = contador.lock().unwrap();
        *c += 1;
        println!("counter: {}", *c);
    } // MutexGuard is released here automatically

    // To share between threads, combine with Arc (see example 43)
    use std::sync::Arc;
    let contador = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&contador);
        let h = thread::spawn(move || {
            let mut val = c.lock().unwrap();
            *val += 1;
        });
        handles.push(h);
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("final: {}", *contador.lock().unwrap());
}
```

## Explanation

- `Mutex::new(0)` — creates a Mutex protecting the value `0`.
- `contador.lock().unwrap()` — acquires the lock; returns `MutexGuard<i32>` which gives access to the inner value; `.unwrap()` handles the poisoned mutex case (thread panicked).
- `*c += 1` — the `*` dereferences the `MutexGuard` to access the underlying `i32`.
- The `{ ... }` block ensures the `MutexGuard` (and thus the lock) is released when the braces close.
- `Arc::new(Mutex::new(0))` — combines `Arc` and `Mutex` to allow multiple thread-safe owners with exclusive access.
- `Arc::clone(&contador)` — clones the `Arc` pointer (increments atomic counter); the underlying `Mutex` is shared.
- The final result is always 5 since threads acquire the lock exclusively one at a time.

## How to Run

```bash
cargo run
```
