// Implementações — impl blocks e traits da std

use std::fmt;

struct Ponto {
    x: f64,
    y: f64,
}

impl Ponto {
    fn novo(x: f64, y: f64) -> Self {
        Ponto { x, y }
    }

    fn distancia(&self, outro: &Ponto) -> f64 {
        ((self.x - outro.x).powi(2) + (self.y - outro.y).powi(2)).sqrt()
    }
}

// Implementar Display para impressão personalizada
impl fmt::Display for Ponto {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// Implementar operador + com Add
use std::ops::Add;

impl Add for Ponto {
    type Output = Ponto;
    fn add(self, outro: Ponto) -> Ponto {
        Ponto::novo(self.x + outro.x, self.y + outro.y)
    }
}

fn main() {
    let p1 = Ponto::novo(1.0, 2.0);
    let p2 = Ponto::novo(4.0, 6.0);

    println!("p1: {}", p1);
    println!("p2: {}", p2);
    println!("distância: {:.2}", p1.distancia(&p2));

    let p3 = Ponto::novo(1.0, 2.0) + Ponto::novo(3.0, 4.0);
    println!("soma: {}", p3);
}
