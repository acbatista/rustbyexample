// While — laço com condição de entrada

fn main() {
    let mut numero = 3;

    // Executa enquanto a condição for verdadeira
    while numero != 0 {
        println!("{}!", numero);
        numero -= 1;
    }
    println!("LANÇAR!");

    // while let: combina while com pattern matching
    let mut pilha = vec![1, 2, 3];
    while let Some(topo) = pilha.pop() {
        println!("topo: {}", topo);
    }
}
