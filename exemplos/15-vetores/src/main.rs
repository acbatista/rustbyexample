// Vetores — arrays dinâmicos (heap-allocated)

fn main() {
    // Criar vetor vazio e adicionar elementos
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // Criar com a macro vec!
    let mut frutas = vec!["maçã", "banana", "laranja"];

    // Acessar elemento (retorna referência)
    println!("primeiro: {}", v[0]);

    // get() retorna Option<&T> — mais seguro
    match v.get(10) {
        Some(val) => println!("valor: {}", val),
        None      => println!("índice fora do intervalo"),
    }

    // Remover último elemento
    frutas.pop();
    println!("frutas: {:?}", frutas);

    // Tamanho e capacidade
    println!("len={}, cap={}", v.len(), v.capacity());

    // Iterar
    for n in &v {
        print!("{} ", n);
    }
    println!();
}
