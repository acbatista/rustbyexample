🇧🇷 Português | [🇺🇸 English](README.en.md)

# 18 - Funções

Funções são blocos reutilizáveis de código definidos com a palavra-chave `fn`. Em Rust, o tipo de todos os parâmetros e do valor de retorno deve ser declarado explicitamente — não há inferência de tipo em assinaturas de função. Uma característica marcante é o **retorno implícito**: a última expressão de uma função (sem ponto-e-vírgula) é automaticamente seu valor de retorno.

## Código

```rust
// Funções — definição e chamada

fn main() {
    // Chamar função simples
    saudacao();

    // Funções podem ser definidas após o uso
    let resultado = soma(3, 4);
    println!("3 + 4 = {}", resultado);
}

// Função sem retorno (retorna implicitamente ())
fn saudacao() {
    println!("Olá da função saudacao!");
}

// Parâmetros com tipo obrigatório; -> tipo para retorno
fn soma(a: i32, b: i32) -> i32 {
    // A última expressão sem ; é o valor de retorno
    a + b
}
```

## Explicação

- `fn saudacao()` — define uma função sem parâmetros e sem retorno explícito (retorna `()` implicitamente).
- `fn soma(a: i32, b: i32) -> i32` — função com dois parâmetros inteiros e retorno inteiro; tipos são obrigatórios na assinatura.
- `a + b` — última expressão do corpo sem `;`; é o valor de retorno implícito.
- Funções podem ser chamadas antes de serem definidas no arquivo — Rust não exige ordem de declaração.
- `let resultado = soma(3, 4)` — o valor retornado pela função é capturado em uma variável.

## Como Executar

```bash
cargo run
```
