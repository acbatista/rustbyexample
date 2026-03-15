🇧🇷 Português | [🇺🇸 English](README.en.md)

# 10 - While

O `while` é um laço que avalia uma condição antes de cada iteração e continua executando enquanto ela for verdadeira. Rust também oferece `while let`, que combina o laço com destruturação de padrões: o laço continua enquanto o padrão casar com sucesso, e para automaticamente quando o padrão não corresponder (por exemplo, quando uma pilha fica vazia).

## Código

```rust
// While — laço com condição de entrada

fn main() {
    let mut numero = 3;

    // Executa enquanto a condição for verdadeira
    while numero != 0 {
        println!("{}!", numero);
        numero -= 1;
    }
    println!("LANÇAR!");

    // while let: combina while com pattern matching
    let mut pilha = vec![1, 2, 3];
    while let Some(topo) = pilha.pop() {
        println!("topo: {}", topo);
    }
}
```

## Explicação

- `while numero != 0 { ... }` — verifica a condição antes de cada iteração; quando `numero` chega a 0 o laço termina.
- `numero -= 1` — decrementa `numero` em 1 a cada iteração (operador de subtração e atribuição composta).
- `vec![1, 2, 3]` — cria um vetor dinâmico com os elementos fornecidos.
- `pilha.pop()` — remove e retorna o último elemento do vetor como `Some(valor)`, ou `None` se estiver vazio.
- `while let Some(topo) = pilha.pop()` — continua enquanto `pop()` retornar `Some`; quando o vetor esvaziar e `pop()` retornar `None`, o padrão não casa e o laço para.

## Como Executar

```bash
cargo run
```
