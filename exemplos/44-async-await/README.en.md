[🇧🇷 Português](README.md) | 🇺🇸 English

# 44 - Async / Await

`async`/`await` is Rust's syntax for asynchronous programming. A function marked with `async` returns a `Future` — a value representing a computation to be executed. The `.await` operator suspends the current function until the `Future` completes, without blocking the thread. To execute asynchronous code, a **runtime** such as Tokio is required, which schedules and runs futures concurrently.

## Code

```rust
// Async / Await — asynchronous programming

use tokio::time::{sleep, Duration};

// Async function returns a Future
async fn buscar_dados(id: u32) -> String {
    // Simulates an asynchronous operation (I/O, network, etc.)
    sleep(Duration::from_millis(10)).await;
    format!("data for id {}", id)
}

async fn processar() {
    // await suspends execution until the Future completes
    let resultado = buscar_dados(1).await;
    println!("{}", resultado);

    // Run multiple Futures simultaneously
    let (r1, r2, r3) = tokio::join!(
        buscar_dados(1),
        buscar_dados(2),
        buscar_dados(3),
    );
    println!("{}, {}, {}", r1, r2, r3);
}

// tokio::main starts the async runtime
#[tokio::main]
async fn main() {
    processar().await;
}
```

## Explanation

- `async fn buscar_dados(...)` — declares an async function; the body is not executed when called, but returns a `Future`.
- `sleep(...).await` — suspends the current task without blocking the thread; other tasks can run in the meantime.
- `buscar_dados(1).await` — waits for the `Future` returned by `buscar_dados` to complete.
- `tokio::join!(f1, f2, f3)` — runs multiple futures **concurrently** (not in parallel); waits for all to finish and returns a tuple with the results.
- `#[tokio::main]` — macro that sets up the Tokio runtime and transforms `async fn main` into a valid synchronous `main`.
- Async/await is **zero-cost**: there are no dynamic allocations per await call in many cases.

## How to Run

```bash
cargo run
```
