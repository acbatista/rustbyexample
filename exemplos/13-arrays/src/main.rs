// Arrays — coleções de tamanho fixo e tipo único

fn main() {
    // Array com tipo e tamanho anotados: [tipo; tamanho]
    let numeros: [i32; 5] = [1, 2, 3, 4, 5];

    // Acessar elementos pelo índice
    println!("primeiro: {}", numeros[0]);
    println!("último: {}", numeros[4]);

    // Tamanho do array
    println!("tamanho: {}", numeros.len());

    // Inicializar com o mesmo valor
    let zeros = [0; 10]; // dez zeros
    println!("zeros: {:?}", zeros);

    // Iterar
    for n in &numeros {
        print!("{} ", n);
    }
    println!();

    // Arrays são copiados por valor (stack-allocated)
    let copia = numeros;
    println!("cópia: {:?}", copia);
}
