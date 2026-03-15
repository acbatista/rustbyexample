🇧🇷 Português | [🇺🇸 English](README.en.md)

# 04 - Tipos de Dados

Rust é uma linguagem de tipagem estática e forte: todo valor tem um tipo conhecido em tempo de compilação. Os tipos primitivos incluem inteiros com e sem sinal em diversas larguras, números de ponto flutuante, booleanos e o tipo `char`, que representa um caractere Unicode de 4 bytes (e portanto pode armazenar emojis e outros símbolos fora do ASCII).

## Código

```rust
// Tipos de Dados — os tipos primitivos de Rust

fn main() {
    // Inteiros com sinal: i8, i16, i32, i64, i128, isize
    let inteiro: i32 = -100;

    // Inteiros sem sinal: u8, u16, u32, u64, u128, usize
    let positivo: u32 = 200;

    // Ponto flutuante: f32 e f64
    let flutuante: f64 = 3.14;

    // Booleano
    let verdadeiro: bool = true;
    let falso: bool = false;

    // Caractere (Unicode, 4 bytes)
    let letra: char = 'R';
    let emoji: char = '🦀';

    println!("inteiro: {}", inteiro);
    println!("positivo: {}", positivo);
    println!("flutuante: {}", flutuante);
    println!("bool: {} e {}", verdadeiro, falso);
    println!("char: {} {}", letra, emoji);
}
```

## Explicação

- `i32`, `i64`, etc. — inteiros **com sinal** (podem ser negativos); o número indica a quantidade de bits.
- `u32`, `u64`, etc. — inteiros **sem sinal** (apenas positivos ou zero).
- `isize` / `usize` — inteiros cujo tamanho depende da arquitetura (32 ou 64 bits); `usize` é o tipo padrão para índices.
- `f64` — ponto flutuante de 64 bits (padrão); `f32` existe para situações onde menor precisão é aceitável.
- `bool` — pode ser apenas `true` ou `false`; Rust não converte implicitamente outros tipos para `bool`.
- `char` — sempre 4 bytes (Unicode scalar value); usa aspas simples `' '`, diferente de strings que usam `" "`.

## Como Executar

```bash
cargo run
```
