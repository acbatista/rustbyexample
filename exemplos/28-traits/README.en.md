[🇧🇷 Português](README.md) | 🇺🇸 English

# 28 - Traits

Traits define shared behavior among types — they are the equivalent of interfaces in other languages. A trait declares a set of methods that implementing types must provide. Methods can have default implementations, which implementors can override or inherit. Traits allow writing polymorphic functions that accept any type implementing the required behavior, using the `impl Trait` syntax.

## Code

```rust
// Traits — interfaces and shared behaviors

// Define a trait
trait Descricao {
    fn descrever(&self) -> String;

    // Method with default implementation
    fn imprimir(&self) {
        println!("{}", self.descrever());
    }
}

struct Cachorro {
    nome: String,
}

struct Gato {
    nome: String,
}

// Implement the trait for Cachorro
impl Descricao for Cachorro {
    fn descrever(&self) -> String {
        format!("Dog named {}", self.nome)
    }
}

// Implement the trait for Gato
impl Descricao for Gato {
    fn descrever(&self) -> String {
        format!("Cat named {}", self.nome)
    }
}

// Trait as function parameter (impl Trait)
fn apresentar(animal: &impl Descricao) {
    animal.imprimir();
}

fn main() {
    let dog = Cachorro { nome: String::from("Rex") };
    let cat = Gato { nome: String::from("Miau") };

    apresentar(&dog);
    apresentar(&cat);
}
```

## Explanation

- `trait Descricao { fn descrever(&self) -> String; }` — declares the trait with one required method without a body.
- `fn imprimir(&self) { ... }` — default implementation; implementors inherit this behavior automatically.
- `impl Descricao for Cachorro { ... }` — implements the trait for the `Cachorro` type; only `descrever` needs to be provided.
- `fn apresentar(animal: &impl Descricao)` — `impl Trait` syntax: accepts any reference to a type that implements `Descricao`.
- `animal.imprimir()` — calls the trait's default implementation, which in turn calls `descrever()`.
- Both `Cachorro` and `Gato` are accepted by `apresentar` because both implement `Descricao`.

## How to Run

```bash
cargo run
```
