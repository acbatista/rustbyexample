// Tipos de Dados — os tipos primitivos de Rust

fn main() {
    // Inteiros com sinal: i8, i16, i32, i64, i128, isize
    let inteiro: i32 = -100;

    // Inteiros sem sinal: u8, u16, u32, u64, u128, usize
    let positivo: u32 = 200;

    // Ponto flutuante: f32 e f64
    let flutuante: f64 = 3.14;

    // Booleano
    let verdadeiro: bool = true;
    let falso: bool = false;

    // Caractere (Unicode, 4 bytes)
    let letra: char = 'R';
    let emoji: char = '🦀';

    println!("inteiro: {}", inteiro);
    println!("positivo: {}", positivo);
    println!("flutuante: {}", flutuante);
    println!("bool: {} e {}", verdadeiro, falso);
    println!("char: {} {}", letra, emoji);
}
