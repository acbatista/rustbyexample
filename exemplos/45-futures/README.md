🇧🇷 Português | [🇺🇸 English](README.en.md)

# 45 - Futures

Um `Future` é a abstração fundamental da programação assíncrona em Rust. Representa uma computação que ainda não foi concluída. O runtime executa futures chamando o método `poll`: se a computação terminou, retorna `Poll::Ready(valor)`; caso contrário, retorna `Poll::Pending` e agenda um wake-up para tentar novamente. Normalmente não se implementa `Future` manualmente — a sintaxe `async/await` faz isso automaticamente.

## Código

```rust
// Futures — conceito central do async Rust

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::time::{sleep, Duration};

// Um Future que conta até N antes de completar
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
            // Acorda o executor para tentar novamente
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn exemplo_timeout() {
    // tokio::time::timeout encapsula um Future com prazo
    let resultado = tokio::time::timeout(
        Duration::from_millis(100),
        sleep(Duration::from_millis(10)),
    ).await;
    match resultado {
        Ok(_)  => println!("completou a tempo"),
        Err(_) => println!("timeout!"),
    }
}

#[tokio::main]
async fn main() {
    let c = Contador { max: 5, atual: 0 };
    println!("contador chegou em: {}", c.await);
    exemplo_timeout().await;
}
```

## Explicação

- `impl Future for Contador` — implementação manual do trait `Future`; normalmente feita pelo compilador via `async fn`.
- `type Output = u32` — tipo associado que indica o que o Future produz quando completa.
- `fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<u32>` — método chamado pelo runtime para avançar o future.
- `Pin<&mut Self>` — garante que o future não seja movido de memória durante a execução (necessário para auto-referências).
- `Poll::Ready(valor)` — sinaliza que o future completou com o valor fornecido.
- `Poll::Pending` — sinaliza que o future ainda não completou; o waker deve ser chamado quando estiver pronto.
- `cx.waker().wake_by_ref()` — notifica o executor para chamar `poll` novamente imediatamente.
- `tokio::time::timeout(duracao, future)` — encapsula um future com um prazo máximo de espera.

## Como Executar

```bash
cargo run
```
