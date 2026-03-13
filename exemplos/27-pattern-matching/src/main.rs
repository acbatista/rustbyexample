// Pattern Matching — correspondência de padrões avançada

fn main() {
    // Desestruturação de tupla
    let ponto = (3, -2);
    match ponto {
        (0, 0) => println!("origem"),
        (x, 0) | (0, x) => println!("no eixo: {}", x),
        (x, y) if x > 0 && y > 0 => println!("quadrante I: ({}, {})", x, y),
        (x, y) => println!("outro: ({}, {})", x, y),
    }

    // Guards (condições adicionais)
    let numero = 4;
    match numero {
        n if n < 0 => println!("negativo: {}", n),
        0          => println!("zero"),
        n if n % 2 == 0 => println!("par positivo: {}", n),
        n          => println!("ímpar positivo: {}", n),
    }

    // if let — match simplificado para um padrão
    let Some(valor) = Some(42) else { return; };
    println!("valor: {}", valor);

    // Desestruturação de struct
    struct Ponto { x: i32, y: i32 }
    let p = Ponto { x: 5, y: 10 };
    let Ponto { x, y } = p;
    println!("x={}, y={}", x, y);
}
