// Rc<T> — Reference Counting para múltiplos donos (single-thread)

use std::rc::Rc;

#[derive(Debug)]
struct No {
    valor: i32,
    filhos: Vec<Rc<No>>,
}

fn main() {
    // Rc permite múltiplos donos no mesmo thread
    let a = Rc::new(5);
    let b = Rc::clone(&a); // incrementa contador, não copia dados
    let c = Rc::clone(&a);

    println!("a={}, b={}, c={}", a, b, c);
    println!("strong count: {}", Rc::strong_count(&a)); // 3

    {
        let _d = Rc::clone(&a);
        println!("com _d: {}", Rc::strong_count(&a)); // 4
    }
    println!("sem _d: {}", Rc::strong_count(&a)); // 3

    // Compartilhar nó entre múltiplos pais (grafo/árvore)
    let filho = Rc::new(No { valor: 1, filhos: vec![] });
    let pai1 = Rc::new(No { valor: 10, filhos: vec![Rc::clone(&filho)] });
    let pai2 = Rc::new(No { valor: 20, filhos: vec![Rc::clone(&filho)] });

    println!("filho tem {} donos", Rc::strong_count(&filho));
    println!("pai1: {:?}", pai1.valor);
    println!("pai2: {:?}", pai2.valor);
}
