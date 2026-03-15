🇧🇷 Português | [🇺🇸 English](README.en.md)

# 16 - Strings

Rust possui dois tipos principais de string: `&str` (string slice), que é uma referência imutável a dados de texto armazenados em algum lugar (geralmente no binário ou na stack), e `String`, que é uma string de propriedade exclusiva, mutável e alocada no heap. Compreender a diferença entre os dois é essencial, especialmente porque strings em Rust são sempre codificadas em UTF-8.

## Código

```rust
// Strings — &str vs String

fn main() {
    // &str: string slice, imutável, armazenada na stack/código
    let saudacao: &str = "Olá";

    // String: tipo heap-allocated, mutável
    let mut nome = String::from("Mundo");

    // Concatenar com push_str e push
    nome.push_str("!!!");
    nome.push('?');

    println!("{}, {}", saudacao, nome);

    // Criar String com format!
    let completo = format!("{}, {}!", saudacao, "Rust");
    println!("{}", completo);

    // Comprimento em bytes e em chars
    let emoji = String::from("🦀");
    println!("bytes: {}", emoji.len());         // 4
    println!("chars: {}", emoji.chars().count()); // 1

    // Converter &str para String e vice-versa
    let s: String = "texto".to_string();
    let fatia: &str = &s;
    println!("String: {}, slice: {}", s, fatia);
}
```

## Explicação

- `&str` — referência a uma sequência de bytes UTF-8; tamanho fixo, não pode crescer. String literals como `"Olá"` têm tipo `&str`.
- `String::from("Mundo")` — cria uma `String` de propriedade no heap a partir de um literal.
- `nome.push_str("!!!")` — acrescenta uma fatia de string ao final; `push('?')` acrescenta um único `char`.
- `format!(...)` — macro que formata e retorna uma `String` nova, sem alocar um buffer externo.
- `emoji.len()` — retorna o comprimento em **bytes** (o emoji 🦀 ocupa 4 bytes em UTF-8).
- `emoji.chars().count()` — retorna a quantidade de **caracteres Unicode** (1 neste caso).
- `"texto".to_string()` — converte um `&str` em `String`; `&s` faz o caminho inverso, criando um `&str`.

## Como Executar

```bash
cargo run
```
