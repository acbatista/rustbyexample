// Arc — Atomic Reference Counting para threads

use std::sync::Arc;
use std::thread;

fn main() {
    // Arc permite múltiplos donos entre threads
    // (Rc não é thread-safe; Arc é)
    let dados = Arc::new(vec![1, 2, 3, 4, 5]);
    let mut handles = vec![];

    for i in 0..3 {
        // clone() incrementa o contador de referências
        let dados_clone = Arc::clone(&dados);
        let h = thread::spawn(move || {
            println!("thread {}: soma={}", i,
                dados_clone.iter().sum::<i32>());
        });
        handles.push(h);
    }

    for h in handles {
        h.join().unwrap();
    }

    // O Arc é liberado quando o último clone sai de escopo
    println!("dados originais: {:?}", dados);
    println!("strong count: {}", Arc::strong_count(&dados));
}
