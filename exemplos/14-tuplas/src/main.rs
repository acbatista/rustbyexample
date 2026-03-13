// Tuplas — agrupamento de valores de tipos diferentes

fn main() {
    // Tupla com tipos diferentes
    let pessoa: (&str, u32, f64) = ("Alice", 30, 1.65);

    // Acessar elementos pelo índice com ponto
    println!("nome: {}", pessoa.0);
    println!("idade: {}", pessoa.1);
    println!("altura: {}", pessoa.2);

    // Desestruturação (destructuring)
    let (nome, idade, altura) = pessoa;
    println!("{} tem {} anos e {}m", nome, idade, altura);

    // Tupla unitária () — tipo "vazio"
    let vazia: () = ();
    println!("tupla vazia: {:?}", vazia);

    // Funções podem retornar tuplas
    let (min, max) = min_max(3, 7);
    println!("min={}, max={}", min, max);
}

fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}
