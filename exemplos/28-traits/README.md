🇧🇷 Português | [🇺🇸 English](README.en.md)

# 28 - Traits

Traits definem comportamento compartilhado entre tipos — são o equivalente de interfaces em outras linguagens. Um trait declara um conjunto de métodos que os tipos implementadores devem fornecer. Métodos podem ter implementações padrão, que os implementadores podem sobrescrever ou herdar. Traits permitem escrever funções polimórficas que aceitam qualquer tipo que implemente o comportamento exigido, usando a sintaxe `impl Trait`.

## Código

```rust
// Traits — interfaces e comportamentos compartilhados

// Definir um trait
trait Descricao {
    fn descrever(&self) -> String;

    // Método com implementação padrão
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

// Implementar o trait para Cachorro
impl Descricao for Cachorro {
    fn descrever(&self) -> String {
        format!("Cachorro chamado {}", self.nome)
    }
}

// Implementar o trait para Gato
impl Descricao for Gato {
    fn descrever(&self) -> String {
        format!("Gato chamado {}", self.nome)
    }
}

// Trait como parâmetro de função (impl Trait)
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

## Explicação

- `trait Descricao { fn descrever(&self) -> String; }` — declara o trait com um método obrigatório sem corpo.
- `fn imprimir(&self) { ... }` — implementação padrão; implementadores herdam este comportamento automaticamente.
- `impl Descricao for Cachorro { ... }` — implementa o trait para o tipo `Cachorro`; apenas `descrever` precisa ser fornecido.
- `fn apresentar(animal: &impl Descricao)` — sintaxe `impl Trait`: aceita qualquer referência a um tipo que implemente `Descricao`.
- `animal.imprimir()` — chama a implementação padrão do trait, que por sua vez chama `descrever()`.
- Ambos `Cachorro` e `Gato` são aceitos por `apresentar` pois ambos implementam `Descricao`.

## Como Executar

```bash
cargo run
```
