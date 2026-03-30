[🇧🇷 Português](README.md) | 🇺🇸 English

# 46 - Basic Tokio

Tokio is the most widely used asynchronous runtime in the Rust ecosystem. It provides a futures executor, timing utilities, async file and network I/O, and the ability to spawn concurrent tasks with `tokio::spawn`. Tokio tasks are like lightweight threads — the runtime schedules and runs them on an OS thread pool, enabling high concurrency at low cost.

## Code

```rust
// Basic Tokio — Rust's most popular async runtime

use tokio::fs;
use tokio::io::AsyncWriteExt;
use tokio::time::{sleep, Duration};

// Independent async task
async fn tarefa(id: u32) {
    println!("task {} started", id);
    sleep(Duration::from_millis(id as u64 * 10)).await;
    println!("task {} finished", id);
}

// spawn launches tasks that run concurrently
async fn exemplo_spawn() {
    let mut handles = vec![];
    for i in 1..=3 {
        handles.push(tokio::spawn(tarefa(i)));
    }
    for h in handles {
        h.await.unwrap();
    }
}

// Async file operations
async fn exemplo_arquivo() {
    let mut arquivo = fs::File::create("/tmp/tokio_teste.txt").await.unwrap();
    arquivo.write_all(b"Rust async!\n").await.unwrap();
    let conteudo = fs::read_to_string("/tmp/tokio_teste.txt").await.unwrap();
    println!("file: {}", conteudo.trim());
}

#[tokio::main]
async fn main() {
    exemplo_spawn().await;
    exemplo_arquivo().await;
    println!("done");
}
```

## Explanation

- `tokio::spawn(tarefa(i))` — launches an independent async task; returns a `JoinHandle` that can be awaited.
- `h.await.unwrap()` — waits for the task to finish; `.unwrap()` propagates panic if the task panicked.
- Tasks created with `tokio::spawn` run **concurrently**: task 1 does not need to finish for task 2 to start.
- `fs::File::create(path).await` — creates a file asynchronously (non-blocking).
- `arquivo.write_all(b"...").await` — writes bytes to the file; `b"..."` is a byte slice literal.
- `fs::read_to_string(path).await` — reads the entire file contents as a `String`.
- `AsyncWriteExt` — extension trait that adds async write methods to `File`.

## How to Run

```bash
cargo run
```
