// Mutex — exclusão mútua para acesso seguro a dados

use std::sync::Mutex;
use std::thread;

fn main() {
    // Mutex<T> garante acesso exclusivo
    let contador = Mutex::new(0);

    // lock() bloqueia até obter acesso, retorna MutexGuard
    {
        let mut c = contador.lock().unwrap();
        *c += 1;
        println!("contador: {}", *c);
    } // MutexGuard é liberado aqui automaticamente

    // Para compartilhar entre threads, combine com Arc (veja exemplo 43)
    use std::sync::Arc;
    let contador = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&contador);
        let h = thread::spawn(move || {
            let mut val = c.lock().unwrap();
            *val += 1;
        });
        handles.push(h);
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("final: {}", *contador.lock().unwrap());
}
