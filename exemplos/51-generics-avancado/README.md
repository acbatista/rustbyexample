🇧🇷 Português | [🇺🇸 English](README.en.md)

# 51 - Generics Avançado

Generics avançados em Rust incluem structs e implementações com múltiplos parâmetros de tipo, implementações condicionais (métodos disponíveis apenas quando o tipo satisfaz certos bounds) e tipos phantom. `PhantomData<T>` permite que uma struct "carregue" informação de tipo em tempo de compilação sem armazenar nenhum dado em runtime — útil para garantir type safety em abstrações de unidades de medida, estados de máquina e outras invariantes.

## Código

```rust
// Generics Avançado — técnicas avançadas com generics

use std::fmt::Display;

// Tipo genérico com múltiplos parâmetros
struct Par<T, U> {
    primeiro: T,
    segundo: U,
}

impl<T: Display, U: Display> Par<T, U> {
    fn mostrar(&self) {
        println!("({}, {})", self.primeiro, self.segundo);
    }
}

// Implementação condicional: Display só disponível se T: Display
impl<T: Display + PartialOrd> Par<T, T> {
    fn maior(&self) -> &T {
        if self.primeiro > self.segundo {
            &self.primeiro
        } else {
            &self.segundo
        }
    }
}

// Tipos phantoms: parâmetro de tipo apenas para type safety
use std::marker::PhantomData;

struct Unidade<T> {
    valor: f64,
    _tipo: PhantomData<T>,
}

struct Metros;
struct Quilos;

fn main() {
    let p = Par { primeiro: 10, segundo: 20 };
    p.mostrar();
    println!("maior: {}", p.maior());

    let distancia: Unidade<Metros> = Unidade { valor: 1.5, _tipo: PhantomData };
    let massa: Unidade<Quilos>     = Unidade { valor: 70.0, _tipo: PhantomData };
    println!("distância: {}m, massa: {}kg", distancia.valor, massa.valor);
    // let errado: Unidade<Metros> = massa; // ERRO de tipo!
}
```

## Explicação

- `struct Par<T, U>` — struct com dois parâmetros de tipo independentes.
- `impl<T: Display, U: Display> Par<T, U>` — implementação disponível apenas quando ambos os tipos implementam `Display`.
- `impl<T: Display + PartialOrd> Par<T, T>` — implementação condicional: o método `maior` só existe em `Par<T, T>` (mesmo tipo em ambas as posições) e quando `T: PartialOrd`.
- `PhantomData<T>` — ocupa zero bytes em runtime; informa ao compilador que a struct é "dona" de `T` conceitualmente.
- `Unidade<Metros>` e `Unidade<Quilos>` são tipos distintos; o compilador impede atribuições cruzadas.
- `struct Metros;` e `struct Quilos;` — unit structs usadas apenas como marcadores de tipo.

## Como Executar

```bash
cargo run
```
