🇧🇷 Português | [🇺🇸 English](README.en.md)

# 57 - Macros

Macros em Rust são ferramentas de metaprogramação que geram código em tempo de compilação. As macros declarativas (`macro_rules!`) definem padrões de transformação sintática — semelhante a casamento de padrões sobre tokens de código. Elas permitem criar DSLs, eliminar código repetitivo e implementar funcionalidades que funções comuns não conseguem (como número variável de argumentos). Macros procedurais (`#[derive]`, `#[tokio::main]`) são ainda mais poderosas, mas requerem uma crate separada.

## Código

```rust
// Macros — metaprogramação em Rust

// Macro declarativa com macro_rules!
macro_rules! dizer_ola {
    // Padrão sem argumento
    () => {
        println!("Olá, mundo!");
    };
    // Padrão com um identificador
    ($nome:expr) => {
        println!("Olá, {}!", $nome);
    };
}

// Macro variádica (número variável de argumentos)
macro_rules! criar_vec {
    ($($x:expr),*) => {
        {
            let mut v = Vec::new();
            $(v.push($x);)*
            v
        }
    };
}

// Macro que gera código repetitivo
macro_rules! impl_display_simples {
    ($tipo:ty) => {
        impl std::fmt::Display for $tipo {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "{:?}", self)
            }
        }
    };
}

#[derive(Debug)]
struct Ponto { x: i32, y: i32 }

impl_display_simples!(Ponto);

fn main() {
    dizer_ola!();
    dizer_ola!("Rust");

    let v = criar_vec![1, 2, 3, 4, 5];
    println!("v: {:?}", v);

    // Macros built-in importantes
    println!("linha: {}", line!());       // número da linha
    println!("arquivo: {}", file!());     // nome do arquivo
    println!("coluna: {}", column!());    // coluna

    let p = Ponto { x: 3, y: 7 };
    println!("ponto: {}", p);            // usa nossa macro impl_display_simples!

    // dbg! imprime expressão e valor (útil para debug)
    let a = dbg!(2 + 3);
    println!("a = {}", a);
}
```

## Explicação

- `macro_rules! dizer_ola { ... }` — define uma macro declarativa com múltiplos braços (padrões).
- `() => { ... }` — braço sem argumentos; `($nome:expr) => { ... }` — braço que captura uma expressão.
- `$nome:expr` — fragmento de captura: `:expr` indica que `$nome` deve ser uma expressão Rust válida.
- `$($x:expr),*` — padrão variádico: captura zero ou mais expressões separadas por vírgula.
- `$(v.push($x);)*` — expansão do padrão variádico: repete o bloco para cada item capturado.
- `impl_display_simples!(Ponto)` — gera automaticamente a implementação de `Display` para `Ponto`, eliminando código repetitivo.
- `line!()`, `file!()`, `column!()` — macros built-in que expandem para metadados do código-fonte em compile time.
- `dbg!(expr)` — imprime o arquivo, linha, expressão e valor no `stderr`; retorna o valor para não interromper o fluxo.

## Como Executar

```bash
cargo run
```
