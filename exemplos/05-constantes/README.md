🇧🇷 Português | [🇺🇸 English](README.en.md)

# 05 - Constantes

Constantes em Rust são valores que nunca mudam e existem durante toda a execução do programa. Diferentemente de variáveis, o tipo de uma constante deve ser sempre anotado explicitamente e seu valor deve ser determinável em tempo de compilação. Existe também `static`, similar à `const`, mas com endereço de memória fixo e tempo de vida igual ao do programa.

## Código

```rust
// Constantes — valores fixos em tempo de compilação

// Constantes são declaradas com `const`, fora ou dentro de funções
// O tipo deve ser sempre anotado explicitamente
const MAX_PONTOS: u32 = 100_000;
const PI: f64 = 3.14159265358979;

fn main() {
    println!("Máximo de pontos: {}", MAX_PONTOS);
    println!("PI ≈ {}", PI);

    // Diferença entre const e static:
    // `static` tem endereço fixo de memória
    static VERSAO: &str = "1.0.0";
    println!("Versão: {}", VERSAO);
}
```

## Explicação

- `const MAX_PONTOS: u32 = 100_000` — declara uma constante global. O `_` em `100_000` é um separador visual de milhar, ignorado pelo compilador.
- `const PI: f64 = 3.14159265358979` — constante de ponto flutuante; a anotação `: f64` é obrigatória.
- Constantes com `const` podem ser inlined pelo compilador em cada ponto de uso.
- `static VERSAO: &str = "1.0.0"` — variável estática com endereço de memória único e fixo durante toda a execução; útil quando a identidade do endereço importa.
- Por convenção, nomes de constantes e statics usam `SNAKE_CASE_MAIÚSCULO`.

## Como Executar

```bash
cargo run
```
