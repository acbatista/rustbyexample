🇧🇷 Português | [🇺🇸 English](README.en.md)

# 39 - Threads

Rust oferece suporte a threads do sistema operacional por meio de `std::thread`. O sistema de ownership garante em tempo de compilação que dados compartilhados sejam acessados de forma segura: para usar uma variável em uma nova thread, é necessário transferir sua propriedade com uma `move` closure. O `JoinHandle` retornado por `spawn` permite aguardar o término da thread com `.join()`.

## Código

```rust
// Threads — execução paralela

use std::thread;
use std::time::Duration;

fn main() {
    // Criar uma thread com spawn
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("thread filha: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    // Thread principal continua executando
    for i in 1..=3 {
        println!("thread principal: {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    // join() espera a thread terminar
    handle.join().unwrap();
    println!("thread filha terminou");

    // move closure: cede ownership para a thread
    let dado = vec![1, 2, 3];
    let h = thread::spawn(move || {
        println!("dado na thread: {:?}", dado);
    });
    h.join().unwrap();
}
```

## Explicação

- `thread::spawn(|| { ... })` — cria uma nova thread do OS que executa a closure em paralelo.
- `thread::sleep(Duration::from_millis(1))` — suspende a thread atual por 1 milissegundo, permitindo que outras threads executem.
- `handle.join().unwrap()` — bloqueia a thread atual até a thread filha terminar; `.unwrap()` propaga panic se a thread filha tiver entrado em panic.
- `move || { ... }` — `move` captura `dado` por valor (move semântico), transferindo ownership para a thread; necessário porque a thread pode outlive o escopo de `dado`.
- A ordem de impressão das mensagens não é determinística — depende do escalonador do OS.

## Como Executar

```bash
cargo run
```
