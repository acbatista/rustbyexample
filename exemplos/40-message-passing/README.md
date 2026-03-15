🇧🇷 Português | [🇺🇸 English](README.en.md)

# 40 - Message Passing

Message passing (passagem de mensagens) é um padrão de concorrência onde threads se comunicam enviando dados por canais em vez de compartilhar memória diretamente. Rust fornece `std::sync::mpsc` (multiple producer, single consumer) para isso. O transmissor (`tx`) envia valores e o receptor (`rx`) os recebe. Quando todos os transmissores são descartados, o canal é fechado e o receptor detecta o fim automaticamente.

## Código

```rust
// Message Passing — comunicação entre threads por mensagens

use std::sync::mpsc;
use std::thread;

fn main() {
    // mpsc: multiple producer, single consumer
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let mensagens = vec!["olá", "do", "thread"];
        for msg in mensagens {
            tx.send(msg).unwrap();
        }
        // tx é descartado aqui, fechando o canal
    });

    // recv() bloqueia até receber uma mensagem
    // O loop termina quando o canal é fechado
    for recebido in rx {
        println!("recebido: {}", recebido);
    }
}
```

## Explicação

- `mpsc::channel()` — cria um canal e retorna um par `(Sender<T>, Receiver<T>)`.
- `tx.send(msg).unwrap()` — envia `msg` pelo canal; retorna `Err` se o receptor tiver sido descartado.
- `move || { ... }` — a closure captura `tx` por valor; necessário para movê-lo para dentro da thread.
- Quando a thread filha termina, `tx` sai de escopo e o canal é fechado.
- `for recebido in rx` — itera sobre mensagens recebidas; o laço termina automaticamente quando o canal fecha (todos os `Sender` foram descartados).
- Essa abordagem segue o lema: "não compartilhe memória para comunicar; comunique para compartilhar memória".

## Como Executar

```bash
cargo run
```
