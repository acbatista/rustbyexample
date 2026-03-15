🇧🇷 Português | [🇺🇸 English](README.en.md)

# 54 - Rc

`Rc<T>` (Reference Counting) permite que um mesmo valor tenha **múltiplos donos** dentro de uma única thread. Cada `Rc::clone` incrementa um contador de referências, e cada vez que um clone sai de escopo o contador é decrementado; quando chega a zero, o valor é liberado. `Rc<T>` é ideal para estruturas de dados como grafos e árvores onde um nó pode ser referenciado por múltiplos pais. Para uso entre threads, use `Arc<T>`.

## Código

```rust
// Rc<T> — Reference Counting para múltiplos donos (single-thread)

use std::rc::Rc;

#[derive(Debug)]
struct No {
    valor: i32,
    filhos: Vec<Rc<No>>,
}

fn main() {
    // Rc permite múltiplos donos no mesmo thread
    let a = Rc::new(5);
    let b = Rc::clone(&a); // incrementa contador, não copia dados
    let c = Rc::clone(&a);

    println!("a={}, b={}, c={}", a, b, c);
    println!("strong count: {}", Rc::strong_count(&a)); // 3

    {
        let _d = Rc::clone(&a);
        println!("com _d: {}", Rc::strong_count(&a)); // 4
    }
    println!("sem _d: {}", Rc::strong_count(&a)); // 3

    // Compartilhar nó entre múltiplos pais (grafo/árvore)
    let filho = Rc::new(No { valor: 1, filhos: vec![] });
    let pai1 = Rc::new(No { valor: 10, filhos: vec![Rc::clone(&filho)] });
    let pai2 = Rc::new(No { valor: 20, filhos: vec![Rc::clone(&filho)] });

    println!("filho tem {} donos", Rc::strong_count(&filho));
    println!("pai1: {:?}", pai1.valor);
    println!("pai2: {:?}", pai2.valor);
}
```

## Explicação

- `Rc::new(5)` — coloca o valor `5` no heap envolvido em um contador de referências.
- `Rc::clone(&a)` — cria um novo ponteiro para o **mesmo dado**; incrementa o contador de referências. Não copia os dados.
- `Rc::strong_count(&a)` — retorna o número atual de clones `Rc` vivos que apontam para o mesmo dado.
- Quando `_d` sai do bloco `{ }`, o contador volta de 4 para 3.
- `Vec<Rc<No>>` — o filho pode ser compartilhado por `pai1` e `pai2` sem cópia, graças ao `Rc`.
- `Rc<T>` não é `Send` nem `Sync`: **não pode ser usado entre threads**. Para isso, use `Arc<T>`.
- `Rc` usa contagem de referências **não-atômica**, sendo mais eficiente que `Arc` em código single-thread.

## Como Executar

```bash
cargo run
```
