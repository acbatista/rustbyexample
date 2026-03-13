// RefCell<T> — mutabilidade interior (interior mutability)

use std::cell::RefCell;
use std::rc::Rc;

// RefCell<T> permite mutação mesmo com referência imutável
// Verificação das regras de borrowing ocorre em RUNTIME, não compile time

fn main() {
    // borrow() → Ref<T>; borrow_mut() → RefMut<T>
    let dado = RefCell::new(vec![1, 2, 3]);

    // Leitura
    println!("dado: {:?}", dado.borrow());

    // Mutação através de referência imutável ao RefCell
    dado.borrow_mut().push(4);
    println!("após push: {:?}", dado.borrow());

    // Padrão comum: Rc<RefCell<T>> — múltiplos donos + mutabilidade
    let compartilhado = Rc::new(RefCell::new(0));

    let clone1 = Rc::clone(&compartilhado);
    let clone2 = Rc::clone(&compartilhado);

    *clone1.borrow_mut() += 10;
    *clone2.borrow_mut() += 20;

    println!("valor compartilhado: {}", compartilhado.borrow());

    // CUIDADO: dois borrow_mut simultâneos causam panic em runtime!
    // let _r1 = dado.borrow_mut();
    // let _r2 = dado.borrow_mut(); // panic!
}
