// Funções Genéricas — código que funciona com vários tipos

fn main() {
    // A função maior<T> funciona com qualquer tipo que implemente PartialOrd
    println!("maior: {}", maior(10, 20));
    println!("maior: {}", maior(3.14, 2.71));
    println!("maior: {}", maior('a', 'z'));

    // Wrap genérico
    let embrulho = embrulhar(42);
    println!("embrulhado: {:?}", embrulho);
}

// T deve implementar PartialOrd para comparar
fn maior<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// Retorno genérico
fn embrulhar<T>(valor: T) -> Vec<T> {
    vec![valor]
}
