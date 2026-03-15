🇧🇷 Português | [🇺🇸 English](README.en.md)

# 20 - Retorno de Valores

Rust oferece duas formas de retornar valores de uma função: o retorno implícito (última expressão sem ponto-e-vírgula) e o retorno explícito com a palavra-chave `return`. Além de tipos primitivos, funções podem retornar tuplas para múltiplos valores, ou `Option<T>` para indicar que o resultado pode não existir, tornando a ausência de valor explícita e obrigando o chamador a tratá-la.

## Código

```rust
// Retorno de Valores — como funções retornam dados

fn main() {
    // Retorno implícito: última expressão sem ponto-e-vírgula
    println!("quadrado de 4: {}", quadrado(4));

    // Retorno explícito com `return`
    println!("fatorial de 5: {}", fatorial(5));

    // Retornar tupla
    let (q, r) = dividir(17, 5);
    println!("17 / 5 = {} resto {}", q, r);

    // Retornar Option
    match raiz_quadrada(-4.0) {
        Some(r) => println!("raiz: {}", r),
        None    => println!("raiz de número negativo é indefinida"),
    }
}

fn quadrado(x: i32) -> i32 {
    x * x // sem ponto-e-vírgula: é o valor de retorno
}

fn fatorial(n: u64) -> u64 {
    if n == 0 { return 1; } // return explícito
    n * fatorial(n - 1)
}

fn dividir(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b) // retorna tupla
}

fn raiz_quadrada(x: f64) -> Option<f64> {
    if x < 0.0 { None } else { Some(x.sqrt()) }
}
```

## Explicação

- `x * x` sem `;` — retorno implícito: a expressão é o valor de retorno da função.
- `return 1;` — retorno explícito antecipado; útil para saídas antecipadas em condições especiais.
- `-> (i32, i32)` — função que retorna uma tupla com quociente e resto.
- `-> Option<f64>` — retorno que pode ser `Some(valor)` ou `None`; força o chamador a tratar o caso de ausência.
- `x.sqrt()` — método de ponto flutuante que calcula a raiz quadrada.
- `let (q, r) = dividir(17, 5)` — desestruturação da tupla retornada.

## Como Executar

```bash
cargo run
```
