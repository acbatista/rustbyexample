🇧🇷 Português | [🇺🇸 English](README.en.md)

# 26 - Enums

Enums (enumerações) em Rust são muito mais poderosos do que em outras linguagens: cada variante pode carregar dados de tipos diferentes, funcionando como uma **union tipada e segura**. Isso os torna ideais para modelar dados que podem assumir formas distintas. O `match` é a ferramenta natural para trabalhar com enums, e o compilador garante que todos os casos sejam tratados.

## Código

```rust
// Enums — tipos com variantes

// Enum simples
enum Direcao {
    Norte,
    Sul,
    Leste,
    Oeste,
}

// Enum com dados associados
enum Forma {
    Circulo(f64),          // raio
    Retangulo(f64, f64),   // largura, altura
    Triangulo { base: f64, altura: f64 },
}

fn main() {
    let d = Direcao::Norte;
    match d {
        Direcao::Norte => println!("Indo para o Norte"),
        Direcao::Sul   => println!("Indo para o Sul"),
        Direcao::Leste => println!("Indo para o Leste"),
        Direcao::Oeste => println!("Indo para o Oeste"),
    }

    // Enums com dados
    let formas = vec![
        Forma::Circulo(5.0),
        Forma::Retangulo(4.0, 6.0),
        Forma::Triangulo { base: 3.0, altura: 4.0 },
    ];

    for forma in &formas {
        let area = match forma {
            Forma::Circulo(r)              => std::f64::consts::PI * r * r,
            Forma::Retangulo(l, a)         => l * a,
            Forma::Triangulo { base, altura } => base * altura / 2.0,
        };
        println!("área: {:.2}", area);
    }
}
```

## Explicação

- `enum Direcao { Norte, Sul, Leste, Oeste }` — enum simples sem dados; as variantes são acessadas como `Direcao::Norte`.
- `enum Forma` — enum com variantes heterogêneas: `Circulo` carrega um `f64`, `Retangulo` carrega dois, e `Triangulo` usa campos nomeados.
- `match d { Direcao::Norte => ... }` — o `match` deve cobrir todas as variantes; o compilador dá erro se alguma for esquecida.
- `Forma::Circulo(r)` — ao casar com esta variante, o valor interno `f64` é desestruturado na variável `r`.
- `Forma::Triangulo { base, altura }` — desestruturação de variante com campos nomeados.
- `{:.2}` — formatação com 2 casas decimais.

## Como Executar

```bash
cargo run
```
