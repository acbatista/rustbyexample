// Modules — organização de código em módulos

// Módulo declarado inline
mod matematica {
    // Por padrão, itens são privados
    // `pub` torna-os acessíveis fora do módulo
    pub fn somar(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn subtrair(a: i32, b: i32) -> i32 {
        a - b
    }

    // Submódulo
    pub mod avancado {
        pub fn potencia(base: i32, exp: u32) -> i32 {
            base.pow(exp)
        }
    }
}

// Importar com use
use matematica::somar;
use matematica::avancado::potencia;

fn main() {
    println!("3 + 4 = {}", somar(3, 4));
    println!("10 - 3 = {}", matematica::subtrair(10, 3));
    println!("2^10 = {}", potencia(2, 10));

    // Importar múltiplos itens
    use matematica::{somar as add, subtrair as sub};
    println!("add(1,2)={}, sub(5,3)={}", add(1, 2), sub(5, 3));
}
