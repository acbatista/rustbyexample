🇧🇷 Português | [🇺🇸 English](README.en.md)

# 03 - Variáveis

Em Rust, variáveis são imutáveis por padrão — uma escolha de design que favorece a segurança e a previsibilidade do código. Para tornar uma variável mutável é necessário usar a palavra-chave `mut` explicitamente. O compilador de Rust também possui inferência de tipos, dispensando anotações na maioria dos casos, embora seja possível anotar o tipo manualmente para maior clareza.

## Código

```rust
// Variáveis — declaração e mutabilidade

fn main() {
    // Por padrão, variáveis são imutáveis
    let x = 5;
    println!("x = {}", x);

    // Para tornar mutável, use `mut`
    let mut y = 10;
    println!("y antes = {}", y);
    y = 20;
    println!("y depois = {}", y);

    // Rust infere o tipo, mas você pode anotá-lo
    let z: i32 = 42;
    println!("z = {}", z);

    // Variáveis não utilizadas: prefixe com _
    let _nao_usada = 99;
}
```

## Explicação

- `let x = 5` — declara uma variável imutável. Tentar reatribuir `x` causaria erro de compilação.
- `let mut y = 10` — a palavra-chave `mut` torna `y` mutável, permitindo `y = 20` depois.
- `let z: i32 = 42` — anotação explícita de tipo; `i32` é um inteiro de 32 bits com sinal.
- `let _nao_usada = 99` — o prefixo `_` instrui o compilador a não emitir aviso de variável declarada e não utilizada.
- `{}` dentro de `println!` é um placeholder para impressão formatada.

## Como Executar

```bash
cargo run
```
