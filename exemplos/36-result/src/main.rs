// Result<T, E> — operações que podem falhar

use std::num::ParseIntError;

fn main() {
    // Result é Ok(valor) ou Err(erro)
    let ok: Result<i32, &str> = Ok(42);
    let err: Result<i32, &str> = Err("algo deu errado");

    // unwrap() — obtém o valor (panic se Err)
    println!("ok: {}", ok.unwrap());

    // unwrap_or() — valor padrão se Err
    println!("err: {}", err.unwrap_or(-1));

    // map() / map_err() — transforma Ok ou Err
    let dobrado = ok.map(|x| x * 2);
    println!("dobrado: {:?}", dobrado);

    // Tratamento com match
    match parsear("42") {
        Ok(n)  => println!("parseado: {}", n),
        Err(e) => println!("erro: {}", e),
    }

    match parsear("abc") {
        Ok(n)  => println!("parseado: {}", n),
        Err(e) => println!("erro: {}", e),
    }
}

fn parsear(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse::<i32>()
}
