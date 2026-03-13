// Channels — canais com múltiplos produtores

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    // Clonar o transmissor para múltiplos produtores
    let tx1 = tx.clone();
    let tx2 = tx;

    thread::spawn(move || {
        let msgs = vec!["A1", "A2", "A3"];
        for m in msgs {
            tx1.send(m).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
    });

    thread::spawn(move || {
        let msgs = vec!["B1", "B2", "B3"];
        for m in msgs {
            tx2.send(m).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
    });

    // recv_timeout para não bloquear indefinidamente
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(msg)  => println!("recebido: {}", msg),
            Err(_)   => break,
        }
    }
}
