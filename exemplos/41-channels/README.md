🇧🇷 Português | [🇺🇸 English](README.en.md)

# 41 - Channels

Os canais `mpsc` do Rust suportam **múltiplos produtores** para um único consumidor. Para isso, o `Sender` pode ser clonado com `.clone()`, criando transmissores independentes que podem ser movidos para threads diferentes. Todos os clones compartilham o mesmo canal interno — a thread receptora recebe mensagens de todos os produtores de forma intercalada. O `recv_timeout` evita bloqueio indefinido.

## Código

```rust
// Channels — canais com múltiplos produtores

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    // Clonar o transmissor para múltiplos produtores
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

    // recv_timeout para não bloquear indefinidamente
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(msg)  => println!("recebido: {}", msg),
            Err(_)   => break,
        }
    }
}
```

## Explicação

- `tx.clone()` — cria um novo `Sender` que compartilha o mesmo canal; o original `tx` é movido para `tx2`.
- Cada `Sender` clonado é movido para sua thread com `move ||`.
- Ambas as threads enviam mensagens independentemente; a ordem de chegada no receptor não é garantida.
- `rx.recv_timeout(Duration::from_millis(100))` — tenta receber com timeout; retorna `Ok(msg)` se houver mensagem, ou `Err` se o timeout expirar ou o canal fechar.
- O `loop` termina quando `recv_timeout` retorna `Err`, o que ocorre após todas as threads terminarem e os canais fecharem (após 100ms sem mensagens).
- O padrão "mpsc" — *multiple producer, single consumer* — está expresso nos dois `Sender` e no único `Receiver`.

## Como Executar

```bash
cargo run
```
