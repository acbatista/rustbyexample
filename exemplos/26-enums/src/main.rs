// Enums — tipos com variantes

// Enum simples
enum Direcao {
    Norte,
    Sul,
    Leste,
    Oeste,
}

// Enum com dados associados
enum Forma {
    Circulo(f64),          // raio
    Retangulo(f64, f64),   // largura, altura
    Triangulo { base: f64, altura: f64 },
}

fn main() {
    let d = Direcao::Norte;
    match d {
        Direcao::Norte => println!("Indo para o Norte"),
        Direcao::Sul   => println!("Indo para o Sul"),
        Direcao::Leste => println!("Indo para o Leste"),
        Direcao::Oeste => println!("Indo para o Oeste"),
    }

    // Enums com dados
    let formas = vec![
        Forma::Circulo(5.0),
        Forma::Retangulo(4.0, 6.0),
        Forma::Triangulo { base: 3.0, altura: 4.0 },
    ];

    for forma in &formas {
        let area = match forma {
            Forma::Circulo(r)              => std::f64::consts::PI * r * r,
            Forma::Retangulo(l, a)         => l * a,
            Forma::Triangulo { base, altura } => base * altura / 2.0,
        };
        println!("área: {:.2}", area);
    }
}
