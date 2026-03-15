🇧🇷 Português | [🇺🇸 English](README.en.md)

# 49 - Packages

Um **package** (pacote) é um conjunto de uma ou mais crates gerenciado pelo Cargo, definido por um arquivo `Cargo.toml`. Um package pode conter no máximo uma crate de biblioteca (`src/lib.rs`) e quantas crates binárias quiser (`src/main.rs` e `src/bin/*.rs`). O package também pode conter testes de integração em `tests/` e exemplos em `examples/`.

## Código

```rust
// Packages — pacotes gerenciados pelo Cargo

// Um package contém um ou mais crates e um Cargo.toml.
//
// Regras:
// - Máximo 1 crate de biblioteca (src/lib.rs)
// - Quantas crates binárias quiser (src/main.rs e src/bin/*.rs)
//
// Estrutura típica:
//   meu-pacote/
//   ├── Cargo.toml
//   ├── src/
//   │   ├── main.rs      ← crate binária principal
//   │   ├── lib.rs       ← crate de biblioteca (opcional)
//   │   └── bin/
//   │       └── outro.rs ← crate binária adicional
//   └── tests/
//       └── integracao.rs

fn main() {
    println!("Este é o binário principal do package.");
    println!("Execute: cargo run");
    println!("Para listar binários: cargo build --bins");
}
```

## Explicação

- **Package** — diretório com `Cargo.toml` que descreve metadados (nome, versão, dependências) e organiza as crates.
- `src/main.rs` — arquivo raiz da crate binária principal; seu nome no `Cargo.toml` é o mesmo do package.
- `src/lib.rs` — arquivo raiz da crate de biblioteca (opcional); pode ser importada pela crate binária do mesmo package.
- `src/bin/outro.rs` — crate binária adicional; executada com `cargo run --bin outro`.
- `tests/` — testes de integração que compilam separadamente e importam a crate de biblioteca.
- `cargo build --bins` — compila todas as crates binárias do package.
- Um package pode ter zero crates de biblioteca, mas deve ter pelo menos uma crate (binária ou de biblioteca).

## Como Executar

```bash
cargo run
```
