// Strings — &str vs String

fn main() {
    // &str: string slice, imutável, armazenada na stack/código
    let saudacao: &str = "Olá";

    // String: tipo heap-allocated, mutável
    let mut nome = String::from("Mundo");

    // Concatenar com push_str e push
    nome.push_str("!!!");
    nome.push('?');

    println!("{}, {}", saudacao, nome);

    // Criar String com format!
    let completo = format!("{}, {}!", saudacao, "Rust");
    println!("{}", completo);

    // Comprimento em bytes e em chars
    let emoji = String::from("🦀");
    println!("bytes: {}", emoji.len());         // 4
    println!("chars: {}", emoji.chars().count()); // 1

    // Converter &str para String e vice-versa
    let s: String = "texto".to_string();
    let fatia: &str = &s;
    println!("String: {}, slice: {}", s, fatia);
}
