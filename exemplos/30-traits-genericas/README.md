🇧🇷 Português | [🇺🇸 English](README.en.md)

# 30 - Traits Genéricas

Traits genéricas combinam o poder dos generics com a flexibilidade dos traits. É possível exigir múltiplos bounds em um mesmo parâmetro de tipo usando `+`, e a cláusula `where` oferece uma sintaxe mais legível para casos com muitos bounds. Traits com **tipos associados** (`type Saida`) são uma alternativa aos parâmetros de tipo em traits, útil quando a relação entre o tipo implementador e o tipo de saída é unívoca.

## Código

```rust
// Traits Genéricas — combinando generics e traits

use std::fmt::Display;

// Função genérica com múltiplos bounds de trait
fn imprimir_maior<T: PartialOrd + Display>(a: T, b: T) {
    if a > b {
        println!("maior: {}", a);
    } else {
        println!("maior: {}", b);
    }
}

// Trait com tipo associado
trait Conversor {
    type Saida;
    fn converter(&self) -> Self::Saida;
}

struct Celsius(f64);

impl Conversor for Celsius {
    type Saida = f64; // Fahrenheit
    fn converter(&self) -> f64 {
        self.0 * 9.0 / 5.0 + 32.0
    }
}

// where clause para bounds mais legíveis
fn comparar_e_mostrar<T>(a: T, b: T) -> bool
where
    T: PartialOrd + Display,
{
    println!("comparando {} e {}", a, b);
    a > b
}

fn main() {
    imprimir_maior(10, 20);
    imprimir_maior(3.14, 2.71);

    let temp = Celsius(100.0);
    println!("100°C = {}°F", temp.converter());

    println!("5 > 3? {}", comparar_e_mostrar(5, 3));
}
```

## Explicação

- `T: PartialOrd + Display` — múltiplos bounds com `+`; `T` deve implementar ambos os traits.
- `trait Conversor { type Saida; }` — tipo associado: cada implementação define concretamente o que é `Saida`.
- `impl Conversor for Celsius { type Saida = f64; }` — `Celsius` declara que sua saída de conversão é `f64`.
- `self.0` — acesso ao primeiro campo de uma tuple struct.
- `where T: PartialOrd + Display` — cláusula `where`: equivalente ao bound inline, mas melhora a legibilidade quando há muitos bounds.
- A conversão de Celsius para Fahrenheit é `°C × 9/5 + 32`.

## Como Executar

```bash
cargo run
```
