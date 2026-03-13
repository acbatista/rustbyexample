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
