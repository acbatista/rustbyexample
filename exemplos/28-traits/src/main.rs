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
