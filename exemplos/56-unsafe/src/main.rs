// Unsafe Rust — operações que o compilador não pode verificar

fn main() {
    // unsafe habilita 5 superpoderes:
    // 1. Desreferenciar raw pointers
    // 2. Chamar funções unsafe
    // 3. Implementar traits unsafe
    // 4. Acessar/modificar statics mutáveis
    // 5. Acessar campos de unions

    // 1. Raw pointers: *const T e *mut T
    let x = 5;
    let ptr_const: *const i32 = &x;
    let mut y = 10;
    let ptr_mut: *mut i32 = &mut y;

    unsafe {
        println!("*ptr_const = {}", *ptr_const);
        *ptr_mut = 20;
        println!("*ptr_mut = {}", *ptr_mut);
    }

    // 2. Função unsafe
    unsafe {
        println!("abs(-5) via C: {}", abs(-5));
    }

    // 3. Dividir slice de forma "segura" (mas unsafe internamente)
    let v = [1, 2, 3, 4, 5, 6];
    let (esquerda, direita) = dividir_ao_meio(&v);
    println!("esquerda: {:?}, direita: {:?}", esquerda, direita);
}

// Função externa (FFI — Foreign Function Interface)
extern "C" {
    fn abs(x: i32) -> i32;
}

// Encapsulando unsafe em abstração segura
fn dividir_ao_meio(s: &[i32]) -> (&[i32], &[i32]) {
    let meio = s.len() / 2;
    (&s[..meio], &s[meio..])
}
