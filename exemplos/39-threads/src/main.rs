// Threads — execução paralela

use std::thread;
use std::time::Duration;

fn main() {
    // Criar uma thread com spawn
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("thread filha: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    // Thread principal continua executando
    for i in 1..=3 {
        println!("thread principal: {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    // join() espera a thread terminar
    handle.join().unwrap();
    println!("thread filha terminou");

    // move closure: cede ownership para a thread
    let dado = vec![1, 2, 3];
    let h = thread::spawn(move || {
        println!("dado na thread: {:?}", dado);
    });
    h.join().unwrap();
}
