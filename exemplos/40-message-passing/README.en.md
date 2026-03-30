[🇧🇷 Português](README.md) | 🇺🇸 English

# 40 - Message Passing

Message passing is a concurrency pattern where threads communicate by sending data through channels instead of sharing memory directly. Rust provides `std::sync::mpsc` (multiple producer, single consumer) for this. The transmitter (`tx`) sends values and the receiver (`rx`) receives them. When all transmitters are dropped, the channel closes and the receiver detects the end automatically.

## Code

```rust
// Message Passing — inter-thread communication via messages

use std::sync::mpsc;
use std::thread;

fn main() {
    // mpsc: multiple producer, single consumer
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let mensagens = vec!["hello", "from", "thread"];
        for msg in mensagens {
            tx.send(msg).unwrap();
        }
        // tx is dropped here, closing the channel
    });

    // recv() blocks until a message is received
    // The loop ends when the channel is closed
    for recebido in rx {
        println!("received: {}", recebido);
    }
}
```

## Explanation

- `mpsc::channel()` — creates a channel and returns a `(Sender<T>, Receiver<T>)` pair.
- `tx.send(msg).unwrap()` — sends `msg` through the channel; returns `Err` if the receiver has been dropped.
- `move || { ... }` — the closure captures `tx` by value; necessary to move it into the thread.
- When the child thread finishes, `tx` goes out of scope and the channel closes.
- `for recebido in rx` — iterates over received messages; the loop ends automatically when the channel closes (all `Sender`s dropped).
- This approach follows the motto: "don't communicate by sharing memory; share memory by communicating".

## How to Run

```bash
cargo run
```
