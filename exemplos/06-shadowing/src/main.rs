// Shadowing — redeclarar uma variável com o mesmo nome

fn main() {
    let x = 5;

    // Shadowing: criamos uma nova variável `x` que "esconde" a anterior
    let x = x + 1;

    {
        // Dentro deste bloco, x é uma terceira variável
        let x = x * 2;
        println!("x no bloco interno: {}", x); // 12
    }

    // Fora do bloco, x volta a ser o do escopo externo
    println!("x no escopo externo: {}", x); // 6

    // Shadowing permite mudar o tipo da variável
    let espacos = "   ";        // &str
    let espacos = espacos.len(); // usize
    println!("Número de espaços: {}", espacos);
}
