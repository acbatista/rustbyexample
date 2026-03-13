// Variáveis — declaração e mutabilidade

fn main() {
    // Por padrão, variáveis são imutáveis
    let x = 5;
    println!("x = {}", x);

    // Para tornar mutável, use `mut`
    let mut y = 10;
    println!("y antes = {}", y);
    y = 20;
    println!("y depois = {}", y);

    // Rust infere o tipo, mas você pode anotá-lo
    let z: i32 = 42;
    println!("z = {}", z);

    // Variáveis não utilizadas: prefixe com _
    let _nao_usada = 99;
}
