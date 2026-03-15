🇧🇷 Português | [🇺🇸 English](README.en.md)

# 19 - Parâmetros

A forma como valores são passados para funções em Rust está diretamente ligada ao sistema de ownership. Tipos simples que implementam `Copy` (como inteiros) são copiados automaticamente. Para tipos de heap como `String` e `Vec`, é necessário passar uma referência (`&`) para emprestar sem transferir a propriedade, ou uma referência mutável (`&mut`) quando a função precisa modificar o valor.

## Código

```rust
// Parâmetros — passagem de valores para funções

fn main() {
    // Passagem por valor (copia tipos simples)
    let x = 5;
    dobrar_valor(x);
    println!("x ainda é {}", x); // x não mudou

    // Passagem por referência imutável
    let texto = String::from("Rust");
    imprimir_tamanho(&texto);
    println!("texto ainda existe: {}", texto);

    // Passagem por referência mutável
    let mut v = vec![1, 2, 3];
    adicionar_elemento(&mut v);
    println!("vetor: {:?}", v);
}

fn dobrar_valor(n: i32) {
    println!("dobro: {}", n * 2);
}

fn imprimir_tamanho(s: &String) {
    println!("tamanho: {}", s.len());
}

fn adicionar_elemento(v: &mut Vec<i32>) {
    v.push(42);
}
```

## Explicação

- `dobrar_valor(x)` — `i32` implementa `Copy`, então uma cópia é passada; `x` permanece válido após a chamada.
- `imprimir_tamanho(&texto)` — o `&` empresta `texto` à função sem transferir a propriedade; `texto` continua válido depois.
- `fn imprimir_tamanho(s: &String)` — o parâmetro `s` é uma referência imutável; a função pode ler mas não modificar.
- `adicionar_elemento(&mut v)` — passa uma referência mutável; a função pode modificar o vetor original.
- `fn adicionar_elemento(v: &mut Vec<i32>)` — declara que o parâmetro é uma referência mutável para um `Vec<i32>`.

## Como Executar

```bash
cargo run
```
