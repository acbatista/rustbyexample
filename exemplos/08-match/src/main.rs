// Match — correspondência de padrões (pattern matching)

fn main() {
    let numero = 3;

    // match compara um valor contra vários padrões
    match numero {
        1 => println!("um"),
        2 => println!("dois"),
        3 => println!("três"),
        // _ é o padrão curinga (default)
        _ => println!("outro"),
    }

    // match com intervalos e múltiplos valores
    let ponto = 85u32;
    let conceito = match ponto {
        90..=100 => "A",
        80..=89  => "B",
        70..=79  => "C",
        60..=69  => "D",
        _        => "F",
    };
    println!("Conceito: {}", conceito);

    // match também é uma expressão
    let par_ou_impar = match numero % 2 {
        0 => "par",
        _ => "ímpar",
    };
    println!("{} é {}", numero, par_ou_impar);
}
