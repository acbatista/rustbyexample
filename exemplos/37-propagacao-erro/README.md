🇧🇷 Português | [🇺🇸 English](README.en.md)

# 37 - Propagação de Erro

O operador `?` é o mecanismo idiomático de Rust para propagar erros. Quando usado em uma expressão que retorna `Result` (ou `Option`), ele extrai o valor de `Ok` automaticamente ou retorna `Err` imediatamente para o chamador. Para funções que podem produzir múltiplos tipos de erro, define-se um enum de erros personalizado com implementações de `From` para cada tipo, permitindo que o `?` converta erros automaticamente.

## Código

```rust
// Propagação de Erro com ? — simplificando o tratamento

use std::fs;
use std::io;
use std::num::ParseIntError;

// Tipo de erro personalizado combinando múltiplos erros
#[derive(Debug)]
enum MeuErro {
    Io(io::Error),
    Parse(ParseIntError),
}

impl From<io::Error> for MeuErro {
    fn from(e: io::Error) -> MeuErro { MeuErro::Io(e) }
}

impl From<ParseIntError> for MeuErro {
    fn from(e: ParseIntError) -> MeuErro { MeuErro::Parse(e) }
}

// O operador ? retorna Err automaticamente se a operação falhar
fn ler_e_somar(path: &str) -> Result<i32, MeuErro> {
    let conteudo = fs::read_to_string(path)?; // propaga io::Error
    let numero: i32 = conteudo.trim().parse()?; // propaga ParseIntError
    Ok(numero + 1)
}

fn main() {
    match ler_e_somar("numero.txt") {
        Ok(n)  => println!("resultado: {}", n),
        Err(e) => println!("erro: {:?}", e),
    }

    // Forma compacta com unwrap_or_else
    let r = ler_e_somar("inexistente.txt").unwrap_or_else(|_| -1);
    println!("com fallback: {}", r);
}
```

## Explicação

- `enum MeuErro { Io(...), Parse(...) }` — enum que unifica diferentes tipos de erro em um único tipo.
- `impl From<io::Error> for MeuErro` — implementar `From` permite que o operador `?` converta `io::Error` em `MeuErro` automaticamente.
- `fs::read_to_string(path)?` — se falhar, converte o `io::Error` via `From` e retorna `Err(MeuErro::Io(...))`.
- `conteudo.trim().parse()?` — se falhar, converte o `ParseIntError` via `From` e retorna `Err(MeuErro::Parse(...))`.
- `Ok(numero + 1)` — se tudo correr bem, encapsula o resultado no `Ok`.
- `unwrap_or_else(|_| -1)` — fornece um valor padrão em caso de erro, usando uma closure que ignora o erro (`_`).

## Como Executar

```bash
cargo run
```
