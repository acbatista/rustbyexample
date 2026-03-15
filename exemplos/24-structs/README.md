🇧🇷 Português | [🇺🇸 English](README.en.md)

# 24 - Structs

Structs são tipos de dados personalizados que agrupam campos relacionados sob um único nome. Rust oferece três formas de struct: structs com campos nomeados (a forma mais comum), tuple structs (campos acessados por posição numérica) e unit structs (sem campos, usadas como marcadores ou para implementar traits). Para criar uma instância baseada em outra com apenas alguns campos alterados, existe a sintaxe de atualização `..`.

## Código

```rust
// Structs — estruturas de dados personalizadas

// Struct com campos nomeados
struct Ponto {
    x: f64,
    y: f64,
}

// Tuple struct (campos sem nome)
struct Cor(u8, u8, u8);

// Unit struct (sem campos)
struct Marcador;

fn main() {
    // Instanciar struct
    let p = Ponto { x: 3.0, y: 4.0 };
    println!("ponto: ({}, {})", p.x, p.y);

    // Struct mutável
    let mut p2 = Ponto { x: 0.0, y: 0.0 };
    p2.x = 1.5;
    println!("p2.x = {}", p2.x);

    // Sintaxe de atualização de struct
    let p3 = Ponto { x: 10.0, ..p2 };
    println!("p3: ({}, {})", p3.x, p3.y);

    // Tuple struct
    let vermelho = Cor(255, 0, 0);
    println!("vermelho: ({}, {}, {})", vermelho.0, vermelho.1, vermelho.2);

    // Unit struct
    let _m = Marcador;
}
```

## Explicação

- `struct Ponto { x: f64, y: f64 }` — struct com campos nomeados; cada campo tem nome e tipo.
- `let p = Ponto { x: 3.0, y: 4.0 }` — instanciação com sintaxe de inicialização de campos.
- `p.x` — acesso a campo nomeado com notação de ponto.
- `let mut p2 = ...` — toda a struct deve ser declarada `mut` para que qualquer campo seja modificável.
- `Ponto { x: 10.0, ..p2 }` — sintaxe de atualização: copia os campos não especificados de `p2`.
- `struct Cor(u8, u8, u8)` — tuple struct; campos acessados como `vermelho.0`, `vermelho.1`, `vermelho.2`.
- `struct Marcador` — unit struct sem campos; ocupa zero bytes; útil como token de tipo.

## Como Executar

```bash
cargo run
```
