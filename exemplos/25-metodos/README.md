🇧🇷 Português | [🇺🇸 English](README.en.md)

# 25 - Métodos

Métodos são funções associadas a um tipo, definidas dentro de um bloco `impl`. O primeiro parâmetro de um método de instância é sempre `self` (ou uma referência a ele): `&self` para leitura, `&mut self` para modificação, e `self` para consumir a instância. Funções dentro de `impl` que não recebem `self` são chamadas de **funções associadas** e são invocadas com `::` — o construtor convencional `novo` é o exemplo mais comum.

## Código

```rust
// Métodos — funções associadas a structs

struct Retangulo {
    largura: f64,
    altura: f64,
}

impl Retangulo {
    // Método associado (construtor convencional)
    fn novo(largura: f64, altura: f64) -> Self {
        Retangulo { largura, altura }
    }

    // Método de instância: primeiro parâmetro é &self
    fn area(&self) -> f64 {
        self.largura * self.altura
    }

    fn perimetro(&self) -> f64 {
        2.0 * (self.largura + self.altura)
    }

    // Método que modifica o receptor
    fn escalar(&mut self, fator: f64) {
        self.largura *= fator;
        self.altura *= fator;
    }

    fn e_quadrado(&self) -> bool {
        self.largura == self.altura
    }
}

fn main() {
    let mut r = Retangulo::novo(5.0, 3.0);
    println!("área: {}", r.area());
    println!("perímetro: {}", r.perimetro());
    println!("é quadrado: {}", r.e_quadrado());

    r.escalar(2.0);
    println!("após escalar: {}x{}", r.largura, r.altura);
}
```

## Explicação

- `impl Retangulo { ... }` — bloco de implementação onde métodos e funções associadas são definidos.
- `fn novo(...) -> Self` — função associada (sem `self`); `Self` é um alias para o tipo atual (`Retangulo`). Chamada com `Retangulo::novo(...)`.
- `fn area(&self) -> f64` — método de instância somente-leitura; `&self` empresta a instância sem a consumir.
- `fn escalar(&mut self, fator: f64)` — método mutável; requer que a instância seja `mut` no ponto de chamada.
- `Retangulo { largura, altura }` — quando o nome da variável é igual ao nome do campo, pode-se omitir o `: valor` (field init shorthand).
- `self.largura *= fator` — modifica o campo diretamente via referência mutável.

## Como Executar

```bash
cargo run
```
