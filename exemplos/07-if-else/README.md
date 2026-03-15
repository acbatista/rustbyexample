🇧🇷 Português | [🇺🇸 English](README.en.md)

# 07 - If / Else

O `if`/`else` é a estrutura de controle de fluxo condicional mais básica em Rust. Uma característica importante é que a condição deve ser estritamente do tipo `bool` — Rust não realiza conversões implícitas de outros tipos, como inteiros, para booleano. Além disso, em Rust o `if` é uma **expressão**, o que significa que pode retornar um valor e ser usado diretamente no lado direito de uma atribuição.

## Código

```rust
// If / Else — controle de fluxo condicional

fn main() {
    let numero = 7;

    // Condição deve ser um bool (sem conversão implícita)
    if numero < 5 {
        println!("menor que 5");
    } else if numero == 5 {
        println!("igual a 5");
    } else {
        println!("maior que 5");
    }

    // if é uma expressão: pode retornar valor
    let descricao = if numero % 2 == 0 { "par" } else { "ímpar" };
    println!("{} é {}", numero, descricao);
}
```

## Explicação

- `if numero < 5 { ... }` — avalia a condição; se `true`, executa o bloco. Sem parênteses em volta da condição (diferente de C/Java).
- `else if` — encadeia condições adicionais verificadas na ordem.
- `else` — bloco executado quando nenhuma condição anterior for verdadeira.
- `let descricao = if ... { "par" } else { "ímpar" }` — `if` como expressão: ambos os ramos devem retornar valores do **mesmo tipo**; o resultado é atribuído à variável.
- O operador `%` calcula o resto da divisão inteira.

## Como Executar

```bash
cargo run
```
