🇧🇷 Português | [🇺🇸 English](README.en.md)

# 50 - Cargo

Cargo é o gerenciador de pacotes e sistema de build oficial do Rust. Ele automatiza a compilação, o gerenciamento de dependências, a execução de testes, a formatação do código, a análise estática (linting) e a publicação de pacotes. O arquivo `Cargo.toml` declara metadados e dependências, enquanto `Cargo.lock` garante builds reproduzíveis ao fixar as versões exatas usadas.

## Código

```rust
// Cargo — gerenciador de pacotes e build system

// Este exemplo demonstra features do Cargo via comentários.
//
// Comandos essenciais:
//   cargo new nome       — cria novo projeto
//   cargo build          — compila
//   cargo run            — compila e executa
//   cargo test           — roda testes
//   cargo check          — verifica sem compilar binário
//   cargo add crate      — adiciona dependência
//   cargo update         — atualiza dependências
//   cargo doc --open     — gera e abre documentação
//   cargo fmt            — formata o código
//   cargo clippy         — linter
//   cargo publish        — publica no crates.io
//
// O Cargo.lock garante builds reproduzíveis (commit em binários, .gitignore em libs)

fn main() {
    // Acessar variáveis de ambiente definidas pelo Cargo
    println!("pacote: {}", env!("CARGO_PKG_NAME"));
    println!("versão: {}", env!("CARGO_PKG_VERSION"));
    println!("perfil: {}",
        if cfg!(debug_assertions) { "debug" } else { "release" });
}
```

## Explicação

- `cargo new nome` — cria um novo package com estrutura padrão (`src/main.rs` e `Cargo.toml`).
- `cargo check` — verifica erros de compilação sem gerar o binário final; muito mais rápido que `cargo build`.
- `cargo clippy` — linter que sugere melhorias idiomáticas e detecta erros comuns.
- `cargo fmt` — formata o código conforme o estilo oficial do Rust.
- `env!("CARGO_PKG_NAME")` — macro que expande para o valor da variável de ambiente em **tempo de compilação**; Cargo define várias como `CARGO_PKG_VERSION`, `CARGO_PKG_AUTHORS`, etc.
- `cfg!(debug_assertions)` — macro booleana de tempo de compilação; `true` no perfil `debug`, `false` no `release`.
- `Cargo.lock` — deve ser commitado em projetos binários para garantir reprodutibilidade; em bibliotecas, geralmente adicionado ao `.gitignore`.

## Como Executar

```bash
cargo run
```
