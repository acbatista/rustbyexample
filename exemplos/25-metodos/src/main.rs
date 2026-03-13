// Métodos — funções associadas a structs

struct Retangulo {
    largura: f64,
    altura: f64,
}

impl Retangulo {
    // Método associado (construtor convencional)
    fn novo(largura: f64, altura: f64) -> Self {
        Retangulo { largura, altura }
    }

    // Método de instância: primeiro parâmetro é &self
    fn area(&self) -> f64 {
        self.largura * self.altura
    }

    fn perimetro(&self) -> f64 {
        2.0 * (self.largura + self.altura)
    }

    // Método que modifica o receptor
    fn escalar(&mut self, fator: f64) {
        self.largura *= fator;
        self.altura *= fator;
    }

    fn e_quadrado(&self) -> bool {
        self.largura == self.altura
    }
}

fn main() {
    let mut r = Retangulo::novo(5.0, 3.0);
    println!("área: {}", r.area());
    println!("perímetro: {}", r.perimetro());
    println!("é quadrado: {}", r.e_quadrado());

    r.escalar(2.0);
    println!("após escalar: {}x{}", r.largura, r.altura);
}
