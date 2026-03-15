🇧🇷 Português | [🇺🇸 English](README.en.md)

# 47 - Modules

Módulos organizam o código em namespaces hierárquicos, controlam a visibilidade de itens e evitam conflitos de nomes. Por padrão, todos os itens (funções, structs, enums) são **privados** ao módulo. A palavra-chave `pub` os torna públicos. Módulos podem ser declarados inline com `mod { }` ou em arquivos separados. A diretiva `use` importa itens para o escopo atual, e aliases podem ser criados com `as`.

## Código

```rust
// Modules — organização de código em módulos

// Módulo declarado inline
mod matematica {
    // Por padrão, itens são privados
    // `pub` torna-os acessíveis fora do módulo
    pub fn somar(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn subtrair(a: i32, b: i32) -> i32 {
        a - b
    }

    // Submódulo
    pub mod avancado {
        pub fn potencia(base: i32, exp: u32) -> i32 {
            base.pow(exp)
        }
    }
}

// Importar com use
use matematica::somar;
use matematica::avancado::potencia;

fn main() {
    println!("3 + 4 = {}", somar(3, 4));
    println!("10 - 3 = {}", matematica::subtrair(10, 3));
    println!("2^10 = {}", potencia(2, 10));

    // Importar múltiplos itens
    use matematica::{somar as add, subtrair as sub};
    println!("add(1,2)={}, sub(5,3)={}", add(1, 2), sub(5, 3));
}
```

## Explicação

- `mod matematica { ... }` — declara um módulo inline chamado `matematica`.
- `pub fn somar(...)` — `pub` torna a função visível fora do módulo; sem `pub`, seria acessível apenas dentro de `matematica`.
- `pub mod avancado { ... }` — submódulo público dentro de `matematica`.
- `use matematica::somar` — importa `somar` para o escopo atual, permitindo chamá-la sem o prefixo `matematica::`.
- `matematica::subtrair(10, 3)` — chamada com caminho completo, sem `use`.
- `use matematica::{somar as add, subtrair as sub}` — importa múltiplos itens e cria aliases com `as`.
- `base.pow(exp)` — método de potência para inteiros.

## Como Executar

```bash
cargo run
```
