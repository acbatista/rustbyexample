// Message Passing — comunicação entre threads por mensagens

use std::sync::mpsc;
use std::thread;

fn main() {
    // mpsc: multiple producer, single consumer
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let mensagens = vec!["olá", "do", "thread"];
        for msg in mensagens {
            tx.send(msg).unwrap();
        }
        // tx é descartado aqui, fechando o canal
    });

    // recv() bloqueia até receber uma mensagem
    // O loop termina quando o canal é fechado
    for recebido in rx {
        println!("recebido: {}", recebido);
    }
}
