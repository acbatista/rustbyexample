🇧🇷 Português | [🇺🇸 English](README.en.md)

# 48 - Crates

Uma **crate** é a menor unidade de compilação em Rust. Pode ser binária (contém `fn main()` e gera um executável) ou de biblioteca (sem `fn main()`, importada por outros projetos). O arquivo de entrada de uma crate binária é `src/main.rs`, e de uma biblioteca é `src/lib.rs`. O ecossistema de crates externas é gerenciado pelo Cargo e publicado em [crates.io](https://crates.io).

## Código

```rust
// Crates — unidade de compilação do Rust

// Uma crate é um binário ou uma biblioteca.
// Este arquivo demonstra como usar crates externas.
//
// O Cargo.toml deste exemplo já inclui as dependências.
// Para adicionar uma crate: `cargo add nome_da_crate`
//
// Exemplo: rand para números aleatórios

fn main() {
    // A std é a crate padrão, sempre disponível
    use std::collections::HashMap;
    let mut map: HashMap<&str, i32> = HashMap::new();
    map.insert("rust", 2010);
    println!("rust surgiu em: {:?}", map.get("rust"));

    // Tipos de crates:
    // - Crate binária (bin): tem fn main(), gera executável
    // - Crate de biblioteca (lib): sem fn main(), importada por outros

    // Crate root = arquivo de entrada (main.rs para bin, lib.rs para lib)
    println!("Esta é uma crate binária.");
    println!("O arquivo raiz é src/main.rs");
}
```

## Explicação

- **Crate binária** — tem `fn main()`, produz um executável. O arquivo raiz é `src/main.rs`.
- **Crate de biblioteca** — não tem `fn main()`, exporta itens para outros projetos. O arquivo raiz é `src/lib.rs`.
- `use std::collections::HashMap` — importa `HashMap` da crate `std` (biblioteca padrão), sempre disponível sem declaração no `Cargo.toml`.
- `cargo add nome_da_crate` — comando do Cargo para adicionar uma dependência externa ao `Cargo.toml`.
- `map.get("rust")` — retorna `Option<&i32>`; impresso com `{:?}` (formato debug) mostra `Some(2010)`.
- O **crate root** é o arquivo que o compilador lê primeiro ao compilar a crate.

## Como Executar

```bash
cargo run
```
