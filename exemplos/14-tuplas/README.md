🇧🇷 Português | [🇺🇸 English](README.en.md)

# 14 - Tuplas

Tuplas são coleções de tamanho fixo que podem agrupar valores de **tipos diferentes**. São úteis para retornar múltiplos valores de uma função sem precisar criar uma struct. Os elementos são acessados por índice numérico com notação de ponto (`.0`, `.1`, etc.) ou extraídos de uma vez por desestruturação. A tupla vazia `()` é chamada de "unit type" e representa a ausência de valor significativo.

## Código

```rust
// Tuplas — agrupamento de valores de tipos diferentes

fn main() {
    // Tupla com tipos diferentes
    let pessoa: (&str, u32, f64) = ("Alice", 30, 1.65);

    // Acessar elementos pelo índice com ponto
    println!("nome: {}", pessoa.0);
    println!("idade: {}", pessoa.1);
    println!("altura: {}", pessoa.2);

    // Desestruturação (destructuring)
    let (nome, idade, altura) = pessoa;
    println!("{} tem {} anos e {}m", nome, idade, altura);

    // Tupla unitária () — tipo "vazio"
    let vazia: () = ();
    println!("tupla vazia: {:?}", vazia);

    // Funções podem retornar tuplas
    let (min, max) = min_max(3, 7);
    println!("min={}, max={}", min, max);
}

fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}
```

## Explicação

- `(&str, u32, f64)` — tipo de uma tupla com três elementos de tipos distintos.
- `pessoa.0`, `pessoa.1`, `pessoa.2` — acesso por índice posicional com notação de ponto.
- `let (nome, idade, altura) = pessoa` — desestruturação: extrai os três valores em variáveis individuais de uma vez.
- `()` — unit type; é o tipo de retorno implícito de funções que não retornam valor, e também pode ser usado como marcador.
- `-> (i32, i32)` — função que retorna uma tupla com dois inteiros.
- `let (min, max) = min_max(3, 7)` — desestruturação diretamente no retorno da função.

## Como Executar

```bash
cargo run
```
