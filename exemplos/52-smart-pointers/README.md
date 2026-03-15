🇧🇷 Português | [🇺🇸 English](README.en.md)

# 52 - Smart Pointers

Smart pointers são estruturas que se comportam como ponteiros mas possuem metadados e capacidades adicionais. Em Rust, eles implementam os traits `Deref` (para desreferenciação automática) e `Drop` (para limpeza automática ao sair do escopo). Implementar `Deref` permite que o compilador faça **deref coercion**: converter automaticamente `&MeuTipo` em `&T` quando necessário, integrando o tipo ao resto da linguagem de forma transparente.

## Código

```rust
// Smart Pointers — ponteiros inteligentes em Rust

// Smart pointers implementam Deref e Drop.
// Os principais são: Box<T>, Rc<T>, Arc<T>, RefCell<T>, Cell<T>

use std::ops::Deref;

// Implementar um smart pointer simples
struct MeuBox<T>(T);

impl<T> MeuBox<T> {
    fn novo(x: T) -> MeuBox<T> {
        MeuBox(x)
    }
}

impl<T> Deref for MeuBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn main() {
    // Box<T>: aloca no heap, dono único
    let b = Box::new(5);
    println!("b = {}", b); // Deref automático

    // Nosso MeuBox com Deref
    let mb = MeuBox::novo(String::from("Rust"));
    println!("mb = {}", *mb); // deref explícito
    println!("tamanho: {}", mb.len()); // deref automático em métodos

    // Drop é chamado automaticamente ao fim do escopo
    println!("smart pointers são liberados automaticamente");
}
```

## Explicação

- `impl Deref for MeuBox<T>` — implementa o trait `Deref`; o compilador chama `deref()` automaticamente em muitas situações.
- `type Target = T` — tipo associado que indica o tipo para o qual `MeuBox<T>` derreferencia.
- `fn deref(&self) -> &T { &self.0 }` — retorna referência ao valor interno (primeiro campo da tuple struct).
- `*mb` — deref explícito; o compilador transforma isso em `*(mb.deref())`.
- `mb.len()` — deref coercion automática: `MeuBox<String>` → `String` → o método `len` de `str` é chamado.
- `Drop` é implementado automaticamente para liberar memória; pode ser implementado manualmente para lógica personalizada de limpeza.
- Os smart pointers principais são: `Box<T>` (heap, dono único), `Rc<T>` (múltiplos donos, single-thread), `Arc<T>` (múltiplos donos, multi-thread).

## Como Executar

```bash
cargo run
```
