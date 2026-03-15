🇧🇷 Português | [🇺🇸 English](README.en.md)

# 22 - Closures

Closures são funções anônimas que podem ser armazenadas em variáveis, passadas como argumentos e, diferentemente de funções normais, **capturar variáveis do ambiente em que foram criadas**. Em Rust, closures implementam um dos três traits: `Fn` (captura por referência), `FnMut` (captura por referência mutável) ou `FnOnce` (captura por valor, consumindo a variável). Elas são amplamente usadas com iteradores como `.map()` e `.filter()`.

## Código

```rust
// Closures — funções anônimas que capturam o ambiente

fn main() {
    // Closure simples
    let somar_um = |x| x + 1;
    println!("somar_um(5) = {}", somar_um(5));

    // Closure com tipos anotados
    let multiplicar = |x: i32, y: i32| -> i32 { x * y };
    println!("3 * 4 = {}", multiplicar(3, 4));

    // Closure capturando variável do ambiente (por referência)
    let base = 10;
    let adicionar_base = |x| x + base;
    println!("5 + base = {}", adicionar_base(5));

    // Closures com iteradores
    let numeros = vec![1, 2, 3, 4, 5];
    let dobrados: Vec<i32> = numeros.iter().map(|&x| x * 2).collect();
    println!("dobrados: {:?}", dobrados);

    let pares: Vec<&i32> = numeros.iter().filter(|&&x| x % 2 == 0).collect();
    println!("pares: {:?}", pares);

    // Closure como parâmetro (Fn, FnMut, FnOnce)
    aplicar(5, |x| println!("aplicando: {}", x * x));
}

fn aplicar<F: Fn(i32)>(valor: i32, f: F) {
    f(valor);
}
```

## Explicação

- `|x| x + 1` — sintaxe de closure; parâmetros entre `|`; corpo após (sem chaves para expressões simples).
- `|x: i32, y: i32| -> i32 { x * y }` — closures podem ter tipos anotados, embora geralmente sejam inferidos.
- `let adicionar_base = |x| x + base` — captura `base` do ambiente circundante por referência.
- `numeros.iter().map(|&x| x * 2).collect()` — `map` transforma cada elemento; `collect` materializa o iterador em `Vec`.
- `.filter(|&&x| x % 2 == 0)` — `filter` seleciona elementos; a dupla desreferenciação `&&x` é necessária pelo tipo do iterador.
- `fn aplicar<F: Fn(i32)>` — função que aceita qualquer closure que implemente `Fn(i32)`.

## Como Executar

```bash
cargo run
```
