[🇧🇷 Português](README.md) | 🇺🇸 English

# 45 - Futures

A `Future` is the fundamental abstraction of asynchronous programming in Rust. It represents a computation that has not yet completed. The runtime executes futures by calling the `poll` method: if the computation is done, it returns `Poll::Ready(value)`; otherwise, it returns `Poll::Pending` and schedules a wake-up to try again. Normally you do not implement `Future` manually — the `async/await` syntax does this automatically.

## Code

```rust
// Futures — the core concept of async Rust

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::time::{sleep, Duration};

// A Future that counts up to N before completing
struct Contador {
    max: u32,
    atual: u32,
}

impl Future for Contador {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<u32> {
        self.atual += 1;
        if self.atual >= self.max {
            Poll::Ready(self.atual)
        } else {
            // Wakes the executor to try again
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn exemplo_timeout() {
    // tokio::time::timeout wraps a Future with a deadline
    let resultado = tokio::time::timeout(
        Duration::from_millis(100),
        sleep(Duration::from_millis(10)),
    ).await;
    match resultado {
        Ok(_)  => println!("completed in time"),
        Err(_) => println!("timeout!"),
    }
}

#[tokio::main]
async fn main() {
    let c = Contador { max: 5, atual: 0 };
    println!("counter reached: {}", c.await);
    exemplo_timeout().await;
}
```

## Explanation

- `impl Future for Contador` — manual implementation of the `Future` trait; normally done by the compiler via `async fn`.
- `type Output = u32` — associated type indicating what the Future produces when it completes.
- `fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<u32>` — method called by the runtime to advance the future.
- `Pin<&mut Self>` — ensures the future is not moved in memory during execution (required for self-references).
- `Poll::Ready(value)` — signals that the future completed with the provided value.
- `Poll::Pending` — signals that the future has not yet completed; the waker must be called when ready.
- `cx.waker().wake_by_ref()` — notifies the executor to call `poll` again immediately.
- `tokio::time::timeout(duration, future)` — wraps a future with a maximum wait deadline.

## How to Run

```bash
cargo run
```
