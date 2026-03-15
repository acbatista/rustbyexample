🇧🇷 Português | [🇺🇸 English](README.en.md)

# 44 - Async / Await

`async`/`await` é a sintaxe de Rust para programação assíncrona. Uma função marcada com `async` retorna um `Future` — um valor que representa uma computação a ser executada. O operador `.await` suspende a função atual até que o `Future` complete, sem bloquear a thread. Para executar código assíncrono, é necessário um **runtime** como o Tokio, que agenda e executa os futures de forma concorrente.

## Código

```rust
// Async / Await — programação assíncrona

use tokio::time::{sleep, Duration};

// Função assíncrona retorna um Future
async fn buscar_dados(id: u32) -> String {
    // Simula operação assíncrona (I/O, rede, etc.)
    sleep(Duration::from_millis(10)).await;
    format!("dados do id {}", id)
}

async fn processar() {
    // await suspende a execução até o Future completar
    let resultado = buscar_dados(1).await;
    println!("{}", resultado);

    // Executar múltiplos Futures simultaneamente
    let (r1, r2, r3) = tokio::join!(
        buscar_dados(1),
        buscar_dados(2),
        buscar_dados(3),
    );
    println!("{}, {}, {}", r1, r2, r3);
}

// tokio::main inicia o runtime assíncrono
#[tokio::main]
async fn main() {
    processar().await;
}
```

## Explicação

- `async fn buscar_dados(...)` — declara uma função assíncrona; o corpo não é executado ao ser chamada, mas retorna um `Future`.
- `sleep(...).await` — suspende a execução da task atual sem bloquear a thread; outras tasks podem executar enquanto isso.
- `buscar_dados(1).await` — aguarda a conclusão do `Future` retornado por `buscar_dados`.
- `tokio::join!(f1, f2, f3)` — executa múltiplos futures **concorrentemente** (não paralelamente); aguarda todos terminarem e retorna uma tupla com os resultados.
- `#[tokio::main]` — macro que configura o runtime Tokio e transforma `async fn main` em um `main` síncrono válido.
- Async/await é **zero-cost**: não há alocações dinâmicas por chamada de await em muitos casos.

## Como Executar

```bash
cargo run
```
