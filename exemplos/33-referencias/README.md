🇧🇷 Português | [🇺🇸 English](README.en.md)

# 33 - Referências

Slices são um tipo especial de referência que apontam para uma sequência contígua de elementos em memória sem possuí-la. String slices (`&str`) referenciam parte de uma `String` ou de um literal, enquanto array slices (`&[T]`) referenciam parte de um array ou vetor. O uso de `&str` em vez de `&String` em parâmetros de função é o padrão idiomático em Rust, pois aceita tanto `String` quanto literais de string.

## Código

```rust
// Referências — slices e referências em detalhes

fn main() {
    // String slice: referência a parte de uma String
    let s = String::from("olá mundo");
    let ola = &s[0..3];   // "olá"
    let mundo = &s[4..9]; // "mundo"
    println!("{} {}", ola, mundo);

    // Função que aceita &str funciona com String e literais
    println!("primeira palavra: '{}'", primeira_palavra(&s));
    println!("primeira palavra: '{}'", primeira_palavra("Rust linguagem"));

    // Array slice
    let numeros = [1, 2, 3, 4, 5];
    let meio = &numeros[1..4];
    println!("meio: {:?}", meio);

    // Referências em structs (requerem lifetime — veja exemplo 34)
    // Dangling references são impossíveis em Rust seguro
}

// &str aceita tanto String slices quanto string literals
fn primeira_palavra(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}
```

## Explicação

- `&s[0..3]` — slice dos bytes 0, 1, 2 da string; os limites devem cair em fronteiras de caracteres UTF-8 válidas.
- `&s[4..9]` — slice dos bytes 4 a 8 (limite superior exclusivo).
- `fn primeira_palavra(s: &str) -> &str` — aceita tanto `&String` (via coerção automática) quanto `&str` literal.
- `s.as_bytes()` — converte a string em uma fatia de bytes `&[u8]` para busca byte-a-byte.
- `b' '` — literal de byte do caractere espaço; tipo `u8`.
- `&s[..i]` — slice do início até o índice `i` (exclusive); retorna a primeira palavra.
- `&numeros[1..4]` — slice do array com os elementos nas posições 1, 2, 3.

## Como Executar

```bash
cargo run
```
