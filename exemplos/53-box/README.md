🇧🇷 Português | [🇺🇸 English](README.en.md)

# 53 - Box

`Box<T>` é o smart pointer mais simples: aloca um valor no heap e fornece um único dono. É indispensável em dois cenários: **tipos recursivos** (como listas encadeadas e árvores), cujo tamanho seria infinito sem indireção; e **trait objects** (`Box<dyn Trait>`), que permitem armazenar valores de tipos diferentes em uma mesma coleção através de polimorfismo dinâmico (despacho em runtime).

## Código

```rust
// Box<T> — alocação no heap com dono único

// Principais usos de Box:
// 1. Tipos recursivos (tamanho desconhecido em compile time)
// 2. Trait objects (dyn Trait)
// 3. Transferir ownership de dados grandes sem copiar

// Tipo recursivo com Box: lista encadeada
#[derive(Debug)]
enum Lista {
    Cons(i32, Box<Lista>),
    Nil,
}

// Trait object: polimorfismo em runtime
trait Animal {
    fn falar(&self);
}

struct Cachorro;
struct Gato;

impl Animal for Cachorro { fn falar(&self) { println!("Au!"); } }
impl Animal for Gato     { fn falar(&self) { println!("Miau!"); } }

fn main() {
    // Lista encadeada recursiva
    let lista = Lista::Cons(1,
        Box::new(Lista::Cons(2,
            Box::new(Lista::Cons(3,
                Box::new(Lista::Nil))))));
    println!("{:?}", lista);

    // Vec de trait objects (diferentes tipos, mesmo trait)
    let animais: Vec<Box<dyn Animal>> = vec![
        Box::new(Cachorro),
        Box::new(Gato),
        Box::new(Cachorro),
    ];
    for a in &animais {
        a.falar();
    }
}
```

## Explicação

- `enum Lista { Cons(i32, Box<Lista>), Nil }` — sem o `Box`, o compilador não consegue calcular o tamanho de `Lista` (seria recursivamente infinito); o `Box` quebra a recursão com um ponteiro de tamanho fixo.
- `Box::new(Lista::Cons(...))` — aloca o próximo nó da lista no heap.
- `trait Animal { fn falar(&self); }` — trait que define o comportamento comum.
- `Vec<Box<dyn Animal>>` — vetor de trait objects; `dyn Animal` é um tipo dinâmico que pode ser qualquer tipo que implemente `Animal`.
- `Box<dyn Animal>` — necessário porque `dyn Animal` não tem tamanho conhecido em compile time; o `Box` fornece indireção.
- `a.falar()` — despacho dinâmico: o método correto é chamado via vtable em runtime.

## Como Executar

```bash
cargo run
```
