🇧🇷 Português | [🇺🇸 English](README.en.md)

# 27 - Pattern Matching

Pattern matching em Rust vai muito além do `match` básico. Padrões podem ser usados para desestruturar tuplas, structs e enums, combinar múltiplos padrões com `|`, aplicar condições adicionais com guards (`if`), e extrair valores de forma concisa com `if let`. O compilador verifica a exaustividade dos padrões, garantindo que nenhum caso seja silenciosamente ignorado.

## Código

```rust
// Pattern Matching — correspondência de padrões avançada

fn main() {
    // Desestruturação de tupla
    let ponto = (3, -2);
    match ponto {
        (0, 0) => println!("origem"),
        (x, 0) | (0, x) => println!("no eixo: {}", x),
        (x, y) if x > 0 && y > 0 => println!("quadrante I: ({}, {})", x, y),
        (x, y) => println!("outro: ({}, {})", x, y),
    }

    // Guards (condições adicionais)
    let numero = 4;
    match numero {
        n if n < 0 => println!("negativo: {}", n),
        0          => println!("zero"),
        n if n % 2 == 0 => println!("par positivo: {}", n),
        n          => println!("ímpar positivo: {}", n),
    }

    // if let — match simplificado para um padrão
    let Some(valor) = Some(42) else { return; };
    println!("valor: {}", valor);

    // Desestruturação de struct
    struct Ponto { x: i32, y: i32 }
    let p = Ponto { x: 5, y: 10 };
    let Ponto { x, y } = p;
    println!("x={}, y={}", x, y);
}
```

## Explicação

- `(x, 0) | (0, x)` — o operador `|` combina múltiplos padrões no mesmo braço.
- `(x, y) if x > 0 && y > 0` — guard: condição adicional avaliada apenas se o padrão principal casar.
- `(x, y) => ...` — padrão de captura genérica que vincula ambos os elementos às variáveis `x` e `y`.
- `let Some(valor) = Some(42) else { return; }` — `let...else`: desestruturação obrigatória com saída no caso negativo (Rust 1.65+).
- `let Ponto { x, y } = p` — desestruturação de struct diretamente em um `let`; cria variáveis `x` e `y` com os valores dos campos.

## Como Executar

```bash
cargo run
```
