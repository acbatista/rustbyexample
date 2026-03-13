// Referências — slices e referências em detalhes

fn main() {
    // String slice: referência a parte de uma String
    let s = String::from("olá mundo");
    let ola = &s[0..3];   // "olá"
    let mundo = &s[4..9]; // "mundo"
    println!("{} {}", ola, mundo);

    // Função que aceita &str funciona com String e literais
    println!("primeira palavra: '{}'", primeira_palavra(&s));
    println!("primeira palavra: '{}'", primeira_palavra("Rust linguagem"));

    // Array slice
    let numeros = [1, 2, 3, 4, 5];
    let meio = &numeros[1..4];
    println!("meio: {:?}", meio);

    // Referências em structs (requerem lifetime — veja exemplo 34)
    // Dangling references são impossíveis em Rust seguro
}

// &str aceita tanto String slices quanto string literals
fn primeira_palavra(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}
