🇧🇷 Português | [🇺🇸 English](README.en.md)

# 17 - HashMap

`HashMap<K, V>` é uma coleção de pares chave-valor com tempo de acesso médio O(1). Ao contrário de alguns mapas ordenados, a ordem de iteração de um `HashMap` não é garantida. O método `.entry()` é um padrão idiomático poderoso que permite inserir um valor apenas se a chave ainda não existir, ou atualizá-lo condicionalmente, tudo em uma única operação atômica e eficiente.

## Código

```rust
// HashMap — mapa de chave-valor

use std::collections::HashMap;

fn main() {
    // Criar e inserir
    let mut scores: HashMap<String, u32> = HashMap::new();
    scores.insert(String::from("Alice"), 100);
    scores.insert(String::from("Bob"), 85);

    // Acessar valor (retorna Option)
    if let Some(pontos) = scores.get("Alice") {
        println!("Alice: {}", pontos);
    }

    // entry().or_insert() insere apenas se não existir
    scores.entry(String::from("Carol")).or_insert(70);
    scores.entry(String::from("Alice")).or_insert(0); // não altera Alice

    // Iterar (ordem não garantida)
    for (nome, pontos) in &scores {
        println!("{}: {}", nome, pontos);
    }

    // Atualizar baseado no valor atual
    let texto = "ola mundo ola rust";
    let mut contagem: HashMap<&str, u32> = HashMap::new();
    for palavra in texto.split_whitespace() {
        let count = contagem.entry(palavra).or_insert(0);
        *count += 1;
    }
    println!("{:?}", contagem);
}
```

## Explicação

- `use std::collections::HashMap` — importa `HashMap` do módulo de coleções da biblioteca padrão.
- `scores.insert(chave, valor)` — insere um par; se a chave já existir, substitui o valor anterior.
- `scores.get("Alice")` — retorna `Option<&V>`; `Some(&100)` se existir, `None` caso contrário.
- `scores.entry(chave).or_insert(valor)` — se a chave não existir, insere com o valor padrão; caso contrário, não faz nada. Retorna uma referência mutável ao valor.
- `for (nome, pontos) in &scores` — iteração por referência sobre todos os pares; ordem não é determinística.
- `*count += 1` — o `*` é necessário para desreferenciar o `&mut u32` retornado por `or_insert`.

## Como Executar

```bash
cargo run
```
