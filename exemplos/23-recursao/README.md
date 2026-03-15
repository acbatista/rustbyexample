🇧🇷 Português | [🇺🇸 English](README.en.md)

# 23 - Recursão

Recursão é a técnica de uma função chamar a si mesma para resolver um problema dividindo-o em casos menores. Toda função recursiva precisa de um **caso base** (condição de parada) e um **caso recursivo**. Em Rust, recursão funciona normalmente, mas é importante estar ciente de que Rust não otimiza automaticamente recursão de cauda (tail call optimization), de modo que recursões muito profundas podem causar estouro de pilha.

## Código

```rust
// Recursão — funções que chamam a si mesmas

fn main() {
    // Fatorial recursivo
    println!("fatorial(6) = {}", fatorial(6));

    // Fibonacci recursivo
    println!("fibonacci(10) = {}", fibonacci(10));

    // Contagem regressiva
    contagem_regressiva(5);
}

fn fatorial(n: u64) -> u64 {
    // Caso base: fatorial(0) = 1
    if n == 0 {
        1
    } else {
        // Caso recursivo
        n * fatorial(n - 1)
    }
}

fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,         // F(0) = 0
        1 => 1,         // F(1) = 1
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn contagem_regressiva(n: u32) {
    if n == 0 {
        println!("Fogo!");
        return;
    }
    println!("{}...", n);
    contagem_regressiva(n - 1);
}
```

## Explicação

- `fatorial(n: u64)` — usa `u64` para suportar números maiores; o caso base `n == 0` retorna 1 diretamente.
- `n * fatorial(n - 1)` — caso recursivo: multiplica `n` pelo fatorial do antecessor.
- `fibonacci` usa `match` para definir os dois casos base (`0` e `1`) e o caso recursivo de forma limpa.
- `fibonacci(n - 1) + fibonacci(n - 2)` — implementação direta mas exponencialmente ineficiente; serve para ilustrar recursão.
- `contagem_regressiva` — demonstra recursão com `return` explícito no caso base e chamada recursiva ao final.

## Como Executar

```bash
cargo run
```
