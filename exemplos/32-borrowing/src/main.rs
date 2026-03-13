// Borrowing — empréstimo de referências

fn main() {
    let s = String::from("Rust");

    // Empréstimo imutável: múltiplas referências simultâneas são OK
    let r1 = &s;
    let r2 = &s;
    println!("r1: {}, r2: {}", r1, r2);

    // Empréstimo mutável: apenas uma referência mutável por vez
    let mut texto = String::from("Olá");
    {
        let r_mut = &mut texto;
        r_mut.push_str(", Rust!");
    } // r_mut sai de escopo aqui
    println!("{}", texto);

    // Regra: não pode ter ref mutável e imutável ao mesmo tempo
    // let r_imut = &texto;
    // let r_mut2 = &mut texto; // ERRO!

    // Funções com borrowing
    let tam = calcular_tamanho(&texto);
    println!("'{}' tem {} bytes", texto, tam);
}

fn calcular_tamanho(s: &String) -> usize {
    s.len() // s é devolvida automaticamente ao fim da função
}
