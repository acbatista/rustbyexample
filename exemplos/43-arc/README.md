🇧🇷 Português | [🇺🇸 English](README.en.md)

# 43 - Arc

`Arc<T>` (Atomic Reference Counting) é o equivalente thread-safe de `Rc<T>`. Ele permite que múltiplas threads compartilhem ownership de um mesmo dado imutável. A contagem de referências é incrementada e decrementada atomicamente, garantindo segurança sem locks. Quando a última referência sai de escopo, o valor é liberado. Para dados mutáveis compartilhados entre threads, combina-se `Arc<Mutex<T>>`.

## Código

```rust
// Arc — Atomic Reference Counting para threads

use std::sync::Arc;
use std::thread;

fn main() {
    // Arc permite múltiplos donos entre threads
    // (Rc não é thread-safe; Arc é)
    let dados = Arc::new(vec![1, 2, 3, 4, 5]);
    let mut handles = vec![];

    for i in 0..3 {
        // clone() incrementa o contador de referências
        let dados_clone = Arc::clone(&dados);
        let h = thread::spawn(move || {
            println!("thread {}: soma={}", i,
                dados_clone.iter().sum::<i32>());
        });
        handles.push(h);
    }

    for h in handles {
        h.join().unwrap();
    }

    // O Arc é liberado quando o último clone sai de escopo
    println!("dados originais: {:?}", dados);
    println!("strong count: {}", Arc::strong_count(&dados));
}
```

## Explicação

- `Arc::new(vec![...])` — coloca o vetor no heap e o envolve em um contador de referências atômico.
- `Arc::clone(&dados)` — cria um novo ponteiro `Arc` para o mesmo dado; incrementa o contador de referências atomicamente. Não copia os dados.
- `move ||` — a closure captura `dados_clone` por valor (move), transferindo o `Arc` para a thread.
- `dados_clone.iter().sum::<i32>()` — acessa o vetor somente-leitura através do `Arc`; leitura simultânea por múltiplas threads é segura.
- `Arc::strong_count(&dados)` — retorna o número atual de clones `Arc` vivos; após todas as threads terminarem, deve ser 1.
- `Rc<T>` não implementa `Send` e `Sync`, portanto não pode ser usado entre threads; `Arc<T>` sim.

## Como Executar

```bash
cargo run
```
