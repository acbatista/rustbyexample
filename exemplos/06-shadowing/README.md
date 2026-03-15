🇧🇷 Português | [🇺🇸 English](README.en.md)

# 06 - Shadowing

Shadowing (sombreamento) é a capacidade de redeclarar uma variável com o mesmo nome dentro do mesmo escopo ou em um escopo interno, fazendo com que a nova declaração "esconda" a anterior. Diferentemente de `mut`, o shadowing cria uma variável completamente nova a cada `let`, permitindo inclusive mudar o tipo. Ao sair do escopo interno, a variável original volta a ser visível.

## Código

```rust
// Shadowing — redeclarar uma variável com o mesmo nome

fn main() {
    let x = 5;

    // Shadowing: criamos uma nova variável `x` que "esconde" a anterior
    let x = x + 1;

    {
        // Dentro deste bloco, x é uma terceira variável
        let x = x * 2;
        println!("x no bloco interno: {}", x); // 12
    }

    // Fora do bloco, x volta a ser o do escopo externo
    println!("x no escopo externo: {}", x); // 6

    // Shadowing permite mudar o tipo da variável
    let espacos = "   ";        // &str
    let espacos = espacos.len(); // usize
    println!("Número de espaços: {}", espacos);
}
```

## Explicação

- `let x = x + 1` — cria uma **nova** variável `x` inicializada com o valor antigo mais 1. O `x` original (5) deixa de ser acessível após esta linha.
- O bloco `{ let x = x * 2; ... }` cria um terceiro `x` (12) visível apenas dentro das chaves.
- Ao fechar o bloco `}`, o `x` do escopo externo (6) volta a ser o nome em vigor.
- `let espacos = espacos.len()` — o shadowing permite que `espacos` mude de `&str` para `usize`, algo impossível com simples reatribuição via `mut`.

## Como Executar

```bash
cargo run
```
