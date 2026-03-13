// Smart Pointers — ponteiros inteligentes em Rust

// Smart pointers implementam Deref e Drop.
// Os principais são: Box<T>, Rc<T>, Arc<T>, RefCell<T>, Cell<T>

use std::ops::Deref;

// Implementar um smart pointer simples
struct MeuBox<T>(T);

impl<T> MeuBox<T> {
    fn novo(x: T) -> MeuBox<T> {
        MeuBox(x)
    }
}

impl<T> Deref for MeuBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn main() {
    // Box<T>: aloca no heap, dono único
    let b = Box::new(5);
    println!("b = {}", b); // Deref automático

    // Nosso MeuBox com Deref
    let mb = MeuBox::novo(String::from("Rust"));
    println!("mb = {}", *mb); // deref explícito
    println!("tamanho: {}", mb.len()); // deref automático em métodos

    // Drop é chamado automaticamente ao fim do escopo
    println!("smart pointers são liberados automaticamente");
}
