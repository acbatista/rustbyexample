[🇧🇷 Português](README.md) | 🇺🇸 English

# 39 - Threads

Rust provides support for OS threads via `std::thread`. The ownership system guarantees at compile time that shared data is accessed safely: to use a variable in a new thread, its ownership must be transferred with a `move` closure. The `JoinHandle` returned by `spawn` allows waiting for the thread to finish with `.join()`.

## Code

```rust
// Threads — parallel execution

use std::thread;
use std::time::Duration;

fn main() {
    // Create a thread with spawn
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("child thread: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    // Main thread continues executing
    for i in 1..=3 {
        println!("main thread: {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    // join() waits for the thread to finish
    handle.join().unwrap();
    println!("child thread finished");

    // move closure: transfers ownership to the thread
    let dado = vec![1, 2, 3];
    let h = thread::spawn(move || {
        println!("data in thread: {:?}", dado);
    });
    h.join().unwrap();
}
```

## Explanation

- `thread::spawn(|| { ... })` — creates a new OS thread that executes the closure in parallel.
- `thread::sleep(Duration::from_millis(1))` — suspends the current thread for 1 millisecond, allowing other threads to run.
- `handle.join().unwrap()` — blocks the current thread until the child thread finishes; `.unwrap()` propagates panic if the child thread panicked.
- `move || { ... }` — `move` captures `dado` by value (move semantics), transferring ownership to the thread; necessary because the thread may outlive the scope of `dado`.
- The print order is non-deterministic — it depends on the OS scheduler.

## How to Run

```bash
cargo run
```
