🇧🇷 Português | [🇺🇸 English](README.en.md)

# 01 - Olá Mundo

O programa "Olá Mundo" é o ponto de partida tradicional em qualquer linguagem de programação. Em Rust, todo programa começa pela função `main`, que é o ponto de entrada obrigatório. A impressão de texto na tela é feita com a macro `println!`, que formata e exibe uma linha no terminal seguida de uma quebra de linha.

## Código

```rust
// Olá Mundo — o programa mais simples em Rust

fn main() {
    // println! é uma macro que imprime texto na tela
    println!("Olá, mundo!");
}
```

## Explicação

- `fn main()` — define a função principal, ponto de entrada de todo programa Rust executável.
- `println!("Olá, mundo!")` — `println!` é uma **macro** (indicada pelo `!`), não uma função comum. Ela imprime o texto fornecido seguido de uma nova linha.
- Comentários de linha começam com `//` e são ignorados pelo compilador.

## Como Executar

```bash
cargo run
```
