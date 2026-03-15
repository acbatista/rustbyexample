🇧🇷 Português | [🇺🇸 English](README.en.md)

# 42 - Mutex

`Mutex<T>` (mutual exclusion) garante que apenas uma thread por vez acesse os dados protegidos. Para ler ou modificar o valor, a thread deve adquirir o lock com `.lock()`, que bloqueia até que o lock seja liberado. O lock é liberado automaticamente quando o `MutexGuard` sai de escopo — sem necessidade de chamada explícita. Para compartilhar um `Mutex` entre múltiplas threads, combina-se com `Arc<T>`.

## Código

```rust
// Mutex — exclusão mútua para acesso seguro a dados

use std::sync::Mutex;
use std::thread;

fn main() {
    // Mutex<T> garante acesso exclusivo
    let contador = Mutex::new(0);

    // lock() bloqueia até obter acesso, retorna MutexGuard
    {
        let mut c = contador.lock().unwrap();
        *c += 1;
        println!("contador: {}", *c);
    } // MutexGuard é liberado aqui automaticamente

    // Para compartilhar entre threads, combine com Arc (veja exemplo 43)
    use std::sync::Arc;
    let contador = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&contador);
        let h = thread::spawn(move || {
            let mut val = c.lock().unwrap();
            *val += 1;
        });
        handles.push(h);
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("final: {}", *contador.lock().unwrap());
}
```

## Explicação

- `Mutex::new(0)` — cria um Mutex protegendo o valor `0`.
- `contador.lock().unwrap()` — adquire o lock; retorna `MutexGuard<i32>` que dá acesso ao valor interno; `.unwrap()` trata o caso de mutex envenenado (thread com panic).
- `*c += 1` — o `*` desreferencia o `MutexGuard` para acessar o `i32` subjacente.
- O bloco `{ ... }` garante que o `MutexGuard` (e portanto o lock) seja liberado ao fechar as chaves.
- `Arc::new(Mutex::new(0))` — combina `Arc` e `Mutex` para permitir múltiplos donos thread-safe com acesso exclusivo.
- `Arc::clone(&contador)` — clona o ponteiro `Arc` (incrementa contador atômico); o `Mutex` subjacente é compartilhado.
- O resultado final é sempre 5 pois as threads obtêm o lock exclusivamente uma por vez.

## Como Executar

```bash
cargo run
```
