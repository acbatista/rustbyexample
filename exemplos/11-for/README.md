🇧🇷 Português | [🇺🇸 English](README.en.md)

# 11 - For

O laço `for` em Rust itera sobre qualquer valor que implemente o trait `Iterator`. Isso inclui intervalos numéricos criados com `..` e `..=`, arrays, vetores e muitas outras coleções. A sintaxe é concisa e segura: o compilador garante que o acesso seja sempre válido, eliminando erros de índice fora dos limites que são comuns em laços tradicionais com índice manual.

## Código

```rust
// For — iteração sobre coleções e intervalos

fn main() {
    // Iterar sobre um intervalo (1 até 4, exclusivo no 5)
    for i in 1..5 {
        println!("i = {}", i);
    }

    // Intervalo inclusivo com ..=
    for i in 1..=3 {
        println!("inclusivo: {}", i);
    }

    // Iterar sobre um array
    let frutas = ["maçã", "banana", "laranja"];
    for fruta in &frutas {
        println!("fruta: {}", fruta);
    }

    // enumerate() fornece índice e valor
    for (indice, fruta) in frutas.iter().enumerate() {
        println!("{}: {}", indice, fruta);
    }
}
```

## Explicação

- `for i in 1..5` — itera com `i` assumindo os valores 1, 2, 3, 4 (o limite superior `5` é **exclusivo**).
- `1..=3` — intervalo **inclusivo**; `i` assume os valores 1, 2, 3.
- `for fruta in &frutas` — itera sobre referências aos elementos do array; o `&` evita mover os valores.
- `frutas.iter()` — cria um iterador sobre o array.
- `.enumerate()` — adapta o iterador para produzir pares `(índice, valor)` a cada iteração.
- A desestruturação `(indice, fruta)` extrai os dois componentes do par diretamente no `for`.

## Como Executar

```bash
cargo run
```
