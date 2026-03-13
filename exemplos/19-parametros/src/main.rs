// Parâmetros — passagem de valores para funções

fn main() {
    // Passagem por valor (copia tipos simples)
    let x = 5;
    dobrar_valor(x);
    println!("x ainda é {}", x); // x não mudou

    // Passagem por referência imutável
    let texto = String::from("Rust");
    imprimir_tamanho(&texto);
    println!("texto ainda existe: {}", texto);

    // Passagem por referência mutável
    let mut v = vec![1, 2, 3];
    adicionar_elemento(&mut v);
    println!("vetor: {:?}", v);
}

fn dobrar_valor(n: i32) {
    println!("dobro: {}", n * 2);
}

fn imprimir_tamanho(s: &String) {
    println!("tamanho: {}", s.len());
}

fn adicionar_elemento(v: &mut Vec<i32>) {
    v.push(42);
}
