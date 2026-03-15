🇧🇷 Português | [🇺🇸 English](README.en.md)

# 55 - RefCell

`RefCell<T>` implementa o padrão de **mutabilidade interior**: permite obter referências mutáveis a dados mesmo através de uma referência imutável ao `RefCell`. A diferença crucial é que as regras de borrowing são verificadas em **runtime** (não em compile time), causando `panic` se violadas. O padrão `Rc<RefCell<T>>` combina múltiplos donos com mutabilidade, sendo muito usado em estruturas de dados em grafos e simulações.

## Código

```rust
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
```

## Explicação

- `RefCell::new(vec![...])` — envolve o vetor em um `RefCell` que rastreia borrows em runtime.
- `dado.borrow()` — retorna `Ref<T>`, uma referência imutável com guard; as regras de borrowing são verificadas agora.
- `dado.borrow_mut()` — retorna `RefMut<T>`, uma referência mutável com guard; `panic` se já existir qualquer outro borrow ativo.
- `dado.borrow_mut().push(4)` — modifica o vetor mesmo que `dado` seja imutável (`let`, não `let mut`).
- `Rc<RefCell<T>>` — padrão idiomático: `Rc` fornece múltiplos donos e `RefCell` fornece mutabilidade interior.
- `*clone1.borrow_mut() += 10` — `*` desreferencia o `RefMut<i32>` para acessar o `i32`.
- Dois `borrow_mut()` simultâneos violam as regras de borrowing e causam `panic` em runtime — diferentemente de `Mutex` que bloqueia a thread.

## Como Executar

```bash
cargo run
```
