// Traits Genéricas — combinando generics e traits

use std::fmt::Display;

// Função genérica com múltiplos bounds de trait
fn imprimir_maior<T: PartialOrd + Display>(a: T, b: T) {
    if a > b {
        println!("maior: {}", a);
    } else {
        println!("maior: {}", b);
    }
}

// Trait com tipo associado
trait Conversor {
    type Saida;
    fn converter(&self) -> Self::Saida;
}

struct Celsius(f64);

impl Conversor for Celsius {
    type Saida = f64; // Fahrenheit
    fn converter(&self) -> f64 {
        self.0 * 9.0 / 5.0 + 32.0
    }
}

// where clause para bounds mais legíveis
fn comparar_e_mostrar<T>(a: T, b: T) -> bool
where
    T: PartialOrd + Display,
{
    println!("comparando {} e {}", a, b);
    a > b
}

fn main() {
    imprimir_maior(10, 20);
    imprimir_maior(3.14, 2.71);

    let temp = Celsius(100.0);
    println!("100°C = {}°F", temp.converter());

    println!("5 > 3? {}", comparar_e_mostrar(5, 3));
}
