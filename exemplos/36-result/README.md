🇧🇷 Português | [🇺🇸 English](README.en.md)

# 36 - Result

`Result<T, E>` é o tipo de Rust para operações que podem falhar com um erro recuperável. É um enum com duas variantes: `Ok(T)` para sucesso com valor, e `Err(E)` para falha com informação do erro. É a base do tratamento de erros idiomático em Rust — alternativa ao uso de exceções de outras linguagens. O compilador força o tratamento explícito do caso de erro, tornando o código mais robusto.

## Código

```rust
// Result<T, E> — operações que podem falhar

use std::num::ParseIntError;

fn main() {
    // Result é Ok(valor) ou Err(erro)
    let ok: Result<i32, &str> = Ok(42);
    let err: Result<i32, &str> = Err("algo deu errado");

    // unwrap() — obtém o valor (panic se Err)
    println!("ok: {}", ok.unwrap());

    // unwrap_or() — valor padrão se Err
    println!("err: {}", err.unwrap_or(-1));

    // map() / map_err() — transforma Ok ou Err
    let dobrado = ok.map(|x| x * 2);
    println!("dobrado: {:?}", dobrado);

    // Tratamento com match
    match parsear("42") {
        Ok(n)  => println!("parseado: {}", n),
        Err(e) => println!("erro: {}", e),
    }

    match parsear("abc") {
        Ok(n)  => println!("parseado: {}", n),
        Err(e) => println!("erro: {}", e),
    }
}

fn parsear(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse::<i32>()
}
```

## Explicação

- `Ok(42)` — variante de sucesso contendo o valor `42`.
- `Err("algo deu errado")` — variante de falha contendo a descrição do erro.
- `ok.unwrap()` — extrai o valor de `Ok`; **causa `panic`** se for `Err`. Use em testes ou quando a falha é impossível.
- `err.unwrap_or(-1)` — retorna `-1` quando é `Err`; seguro.
- `ok.map(|x| x * 2)` — transforma o valor dentro de `Ok`; `Err` passa inalterado.
- `match parsear("42") { Ok(n) => ..., Err(e) => ... }` — tratamento exaustivo e explícito dos dois casos.
- `s.trim().parse::<i32>()` — converte string para inteiro; retorna `Result<i32, ParseIntError>`.

## Como Executar

```bash
cargo run
```
