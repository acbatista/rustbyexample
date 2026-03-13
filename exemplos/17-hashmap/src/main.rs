// HashMap — mapa de chave-valor

use std::collections::HashMap;

fn main() {
    // Criar e inserir
    let mut scores: HashMap<String, u32> = HashMap::new();
    scores.insert(String::from("Alice"), 100);
    scores.insert(String::from("Bob"), 85);

    // Acessar valor (retorna Option)
    if let Some(pontos) = scores.get("Alice") {
        println!("Alice: {}", pontos);
    }

    // entry().or_insert() insere apenas se não existir
    scores.entry(String::from("Carol")).or_insert(70);
    scores.entry(String::from("Alice")).or_insert(0); // não altera Alice

    // Iterar (ordem não garantida)
    for (nome, pontos) in &scores {
        println!("{}: {}", nome, pontos);
    }

    // Atualizar baseado no valor atual
    let texto = "ola mundo ola rust";
    let mut contagem: HashMap<&str, u32> = HashMap::new();
    for palavra in texto.split_whitespace() {
        let count = contagem.entry(palavra).or_insert(0);
        *count += 1;
    }
    println!("{:?}", contagem);
}
