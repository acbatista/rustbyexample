// Recursão — funções que chamam a si mesmas

fn main() {
    // Fatorial recursivo
    println!("fatorial(6) = {}", fatorial(6));

    // Fibonacci recursivo
    println!("fibonacci(10) = {}", fibonacci(10));

    // Contagem regressiva
    contagem_regressiva(5);
}

fn fatorial(n: u64) -> u64 {
    // Caso base: fatorial(0) = 1
    if n == 0 {
        1
    } else {
        // Caso recursivo
        n * fatorial(n - 1)
    }
}

fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,         // F(0) = 0
        1 => 1,         // F(1) = 1
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn contagem_regressiva(n: u32) {
    if n == 0 {
        println!("Fogo!");
        return;
    }
    println!("{}...", n);
    contagem_regressiva(n - 1);
}
