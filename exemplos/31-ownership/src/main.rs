// Ownership — o sistema de propriedade do Rust

fn main() {
    // Cada valor tem exatamente um dono
    let s1 = String::from("olá"); // s1 é dono

    // Move: s1 perde a propriedade ao ser atribuído a s2
    let s2 = s1;
    // println!("{}", s1); // ERRO: s1 foi movido!
    println!("s2: {}", s2);

    // Tipos Copy (stack) são copiados automaticamente
    let x = 5;
    let y = x; // x ainda é válido (i32 implementa Copy)
    println!("x={}, y={}", x, y);

    // Clone: cópia profunda explícita (heap)
    let s3 = String::from("mundo");
    let s4 = s3.clone();
    println!("s3={}, s4={}", s3, s4);

    // Ownership em funções: valor é movido ao ser passado
    let s5 = String::from("texto");
    tomar_propriedade(s5);
    // println!("{}", s5); // ERRO: s5 foi movido para a função

    // Para manter a propriedade, retorne o valor
    let s6 = String::from("devolver");
    let s7 = devolver(s6);
    println!("s7: {}", s7);
}

fn tomar_propriedade(s: String) {
    println!("dentro da função: {}", s);
} // s é descartado aqui

fn devolver(s: String) -> String {
    s // retorna a propriedade ao chamador
}
