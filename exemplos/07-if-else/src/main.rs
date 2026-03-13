// If / Else — controle de fluxo condicional

fn main() {
    let numero = 7;

    // Condição deve ser um bool (sem conversão implícita)
    if numero < 5 {
        println!("menor que 5");
    } else if numero == 5 {
        println!("igual a 5");
    } else {
        println!("maior que 5");
    }

    // if é uma expressão: pode retornar valor
    let descricao = if numero % 2 == 0 { "par" } else { "ímpar" };
    println!("{} é {}", numero, descricao);
}
