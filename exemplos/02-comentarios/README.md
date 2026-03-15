🇧🇷 Português | [🇺🇸 English](README.en.md)

# 02 - Comentários

Comentários são anotações no código-fonte que o compilador ignora completamente. Em Rust existem quatro formas de comentar: comentários de linha (`//`), comentários de bloco (`/* */`), doc comments de item (`///`) e doc comments de módulo (`//!`). Os doc comments são especialmente importantes porque são processados pelo `cargo doc` para gerar documentação HTML automaticamente.

## Código

```rust
// Comentários — como documentar código em Rust

// Este é um comentário de linha
// Tudo após "//" é ignorado pelo compilador

fn main() {
    // Comentário dentro de uma função
    println!("Comentários não aparecem na saída");

    /* Comentário de bloco:
       pode ocupar múltiplas linhas */
    println!("Mas este texto aparece!");

    // /// é usado para documentação (doc comments)
    // //! documenta o módulo ou crate atual
}

/// Esta função está documentada com doc comment.
/// Aparece no `cargo doc`.
fn _exemplo_documentado() {}
```

## Explicação

- `// texto` — comentário de linha; tudo após `//` até o fim da linha é ignorado.
- `/* texto */` — comentário de bloco; pode abranger múltiplas linhas.
- `/// texto` — doc comment de item; documenta a função, struct ou módulo seguinte. É processado pelo `cargo doc`.
- `//! texto` — doc comment de módulo; documenta o módulo ou crate que o contém.
- `fn _exemplo_documentado()` — o prefixo `_` suprime o aviso de função não utilizada.

## Como Executar

```bash
cargo run
```
