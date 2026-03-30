[🇧🇷 Português](README.md) | 🇺🇸 English

# 41 - Channels

Rust's `mpsc` channels support **multiple producers** for a single consumer. To achieve this, the `Sender` can be cloned with `.clone()`, creating independent transmitters that can be moved into different threads. All clones share the same underlying channel — the receiver thread receives messages from all producers interleaved. `recv_timeout` avoids indefinite blocking.

## Code

```rust
// Channels — channels with multiple producers

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    // Clone the transmitter for multiple producers
    let tx1 = tx.clone();
    let tx2 = tx;

    thread::spawn(move || {
        let msgs = vec!["A1", "A2", "A3"];
        for m in msgs {
            tx1.send(m).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
    });

    thread::spawn(move || {
        let msgs = vec!["B1", "B2", "B3"];
        for m in msgs {
            tx2.send(m).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
    });

    // recv_timeout to avoid blocking indefinitely
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(msg)  => println!("received: {}", msg),
            Err(_)   => break,
        }
    }
}
```

## Explanation

- `tx.clone()` — creates a new `Sender` sharing the same channel; the original `tx` is moved into `tx2`.
- Each cloned `Sender` is moved into its thread with `move ||`.
- Both threads send messages independently; the order of arrival at the receiver is not guaranteed.
- `rx.recv_timeout(Duration::from_millis(100))` — tries to receive with a timeout; returns `Ok(msg)` if a message is available, or `Err` if the timeout expires or the channel closes.
- The `loop` ends when `recv_timeout` returns `Err`, which happens after all threads finish and channels close (after 100ms with no messages).
- The "mpsc" pattern — *multiple producer, single consumer* — is expressed with two `Sender`s and one `Receiver`.

## How to Run

```bash
cargo run
```
