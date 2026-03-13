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
