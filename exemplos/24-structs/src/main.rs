// Structs — estruturas de dados personalizadas

// Struct com campos nomeados
struct Ponto {
    x: f64,
    y: f64,
}

// Tuple struct (campos sem nome)
struct Cor(u8, u8, u8);

// Unit struct (sem campos)
struct Marcador;

fn main() {
    // Instanciar struct
    let p = Ponto { x: 3.0, y: 4.0 };
    println!("ponto: ({}, {})", p.x, p.y);

    // Struct mutável
    let mut p2 = Ponto { x: 0.0, y: 0.0 };
    p2.x = 1.5;
    println!("p2.x = {}", p2.x);

    // Sintaxe de atualização de struct
    let p3 = Ponto { x: 10.0, ..p2 };
    println!("p3: ({}, {})", p3.x, p3.y);

    // Tuple struct
    let vermelho = Cor(255, 0, 0);
    println!("vermelho: ({}, {}, {})", vermelho.0, vermelho.1, vermelho.2);

    // Unit struct
    let _m = Marcador;
}
