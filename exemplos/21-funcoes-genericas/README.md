🇧🇷 Português | [🇺🇸 English](README.en.md)

# 21 - Funções Genéricas

Funções genéricas permitem escrever código que funciona com múltiplos tipos sem duplicação. Em Rust, os parâmetros de tipo são declarados entre `<>` após o nome da função e podem ter restrições (bounds) de trait que definem quais operações são permitidas sobre eles. O compilador gera versões especializadas para cada tipo utilizado (monomorfização), sem custo de performance em runtime.

## Código

```rust
// Funções Genéricas — código que funciona com vários tipos

fn main() {
    // A função maior<T> funciona com qualquer tipo que implemente PartialOrd
    println!("maior: {}", maior(10, 20));
    println!("maior: {}", maior(3.14, 2.71));
    println!("maior: {}", maior('a', 'z'));

    // Wrap genérico
    let embrulho = embrulhar(42);
    println!("embrulhado: {:?}", embrulho);
}

// T deve implementar PartialOrd para comparar
fn maior<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// Retorno genérico
fn embrulhar<T>(valor: T) -> Vec<T> {
    vec![valor]
}
```

## Explicação

- `fn maior<T: PartialOrd>(a: T, b: T) -> T` — declara um parâmetro de tipo `T` com o bound `PartialOrd`, necessário para usar o operador `>`.
- `maior(10, 20)` — o compilador infere `T = i32` e gera uma versão especializada da função.
- `maior('a', 'z')` — a mesma função reutilizada com `T = char`, que também implementa `PartialOrd`.
- `fn embrulhar<T>(valor: T) -> Vec<T>` — função genérica sem bound; funciona com qualquer tipo.
- `vec![valor]` — cria um vetor de um único elemento do tipo `T`.
- **Monomorfização**: o compilador gera código separado e otimizado para cada tipo usado, sem overhead de runtime.

## Como Executar

```bash
cargo run
```
