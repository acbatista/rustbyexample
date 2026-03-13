// Loop — laço infinito com saída explícita

fn main() {
    let mut contador = 0;

    // `loop` cria um laço infinito
    loop {
        contador += 1;
        println!("contador: {}", contador);

        if contador == 3 {
            break; // sai do loop
        }
    }

    // loop pode retornar um valor via break
    let resultado = loop {
        contador += 1;
        if contador == 6 {
            break contador * 2; // retorna o valor
        }
    };
    println!("resultado do loop: {}", resultado); // 12
}
