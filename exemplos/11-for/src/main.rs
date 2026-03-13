// For — iteração sobre coleções e intervalos

fn main() {
    // Iterar sobre um intervalo (1 até 4, exclusivo no 5)
    for i in 1..5 {
        println!("i = {}", i);
    }

    // Intervalo inclusivo com ..=
    for i in 1..=3 {
        println!("inclusivo: {}", i);
    }

    // Iterar sobre um array
    let frutas = ["maçã", "banana", "laranja"];
    for fruta in &frutas {
        println!("fruta: {}", fruta);
    }

    // enumerate() fornece índice e valor
    for (indice, fruta) in frutas.iter().enumerate() {
        println!("{}: {}", indice, fruta);
    }
}
