🇧🇷 Português | [🇺🇸 English](README.en.md)

# 35 - Option

`Option<T>` é o tipo de Rust para representar a possibilidade de ausência de valor, substituindo o conceito de `null` de outras linguagens de forma segura. É um enum com duas variantes: `Some(T)` quando há um valor, e `None` quando não há. O compilador obriga o programador a tratar ambos os casos, eliminando erros de referência nula em tempo de compilação. O operador `?` propaga `None` automaticamente em funções que retornam `Option`.

## Código

```rust
// Option<T> — valor que pode ou não existir

fn main() {
    // Option é Some(valor) ou None
    let presente: Option<i32> = Some(42);
    let ausente: Option<i32> = None;

    // unwrap() — obtém o valor (panic se None)
    println!("presente: {}", presente.unwrap());

    // unwrap_or() — valor padrão se None
    println!("ausente: {}", ausente.unwrap_or(0));

    // map() — transforma o valor interno se Some
    let dobrado = presente.map(|x| x * 2);
    println!("dobrado: {:?}", dobrado);

    // if let — extrai o valor se Some
    if let Some(v) = presente {
        println!("valor: {}", v);
    }

    // ? no contexto de Option
    println!("{:?}", achar_primeiro_par(&[1, 3, 5, 4, 7]));
    println!("{:?}", achar_primeiro_par(&[1, 3, 5]));
}

fn primeiro_par(nums: &[i32]) -> Option<i32> {
    nums.iter().find(|&&x| x % 2 == 0).copied()
}

fn achar_primeiro_par(nums: &[i32]) -> Option<String> {
    let par = primeiro_par(nums)?; // retorna None se não encontrar
    Some(format!("primeiro par: {}", par))
}
```

## Explicação

- `Some(42)` — encapsula o valor `42`; `None` representa ausência.
- `presente.unwrap()` — extrai o valor de `Some`; **causa `panic`** se for `None`. Use com cuidado.
- `ausente.unwrap_or(0)` — retorna `0` quando é `None`; seguro.
- `presente.map(|x| x * 2)` — aplica a closure somente se for `Some`, retornando `Some(84)`; `None` passa inalterado.
- `if let Some(v) = presente` — desestruturação condicional: o bloco só executa se for `Some`.
- `primeiro_par(nums)?` — o operador `?` propaga `None` para o chamador imediatamente; elimina `match` verboso.
- `.find(|&&x| x % 2 == 0).copied()` — `find` retorna `Option<&i32>`; `.copied()` converte para `Option<i32>`.

## Como Executar

```bash
cargo run
```
