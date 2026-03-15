🇧🇷 Português | [🇺🇸 English](README.en.md)

# 08 - Match

O `match` é o mecanismo de correspondência de padrões (pattern matching) do Rust. Ele compara um valor contra uma série de padrões e executa o código do primeiro que casar. O compilador garante que todos os casos possíveis sejam cobertos (exaustividade), eliminando uma classe inteira de bugs. Assim como `if`, o `match` também é uma expressão e pode retornar valores.

## Código

```rust
// Match — correspondência de padrões (pattern matching)

fn main() {
    let numero = 3;

    // match compara um valor contra vários padrões
    match numero {
        1 => println!("um"),
        2 => println!("dois"),
        3 => println!("três"),
        // _ é o padrão curinga (default)
        _ => println!("outro"),
    }

    // match com intervalos e múltiplos valores
    let ponto = 85u32;
    let conceito = match ponto {
        90..=100 => "A",
        80..=89  => "B",
        70..=79  => "C",
        60..=69  => "D",
        _        => "F",
    };
    println!("Conceito: {}", conceito);

    // match também é uma expressão
    let par_ou_impar = match numero % 2 {
        0 => "par",
        _ => "ímpar",
    };
    println!("{} é {}", numero, par_ou_impar);
}
```

## Explicação

- `match numero { ... }` — avalia `numero` e compara com cada padrão na ordem; executa o primeiro que corresponder.
- `1 => println!("um")` — cada braço do match tem a forma `padrão => expressão`.
- `_` — padrão curinga que casa com qualquer valor não coberto pelos braços anteriores; equivalente ao `default` de um `switch`.
- `90..=100` — padrão de intervalo inclusivo; corresponde a valores entre 90 e 100 inclusive.
- `let conceito = match ponto { ... }` — o `match` retorna o valor do braço executado, que é atribuído à variável.
- `85u32` — literal inteiro com tipo anotado diretamente no sufixo.

## Como Executar

```bash
cargo run
```
