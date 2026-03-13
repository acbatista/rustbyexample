// Futures — conceito central do async Rust

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::time::{sleep, Duration};

// Um Future que conta até N antes de completar
struct Contador {
    max: u32,
    atual: u32,
}

impl Future for Contador {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<u32> {
        self.atual += 1;
        if self.atual >= self.max {
            Poll::Ready(self.atual)
        } else {
            // Acorda o executor para tentar novamente
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn exemplo_timeout() {
    // tokio::time::timeout encapsula um Future com prazo
    let resultado = tokio::time::timeout(
        Duration::from_millis(100),
        sleep(Duration::from_millis(10)),
    ).await;
    match resultado {
        Ok(_)  => println!("completou a tempo"),
        Err(_) => println!("timeout!"),
    }
}

#[tokio::main]
async fn main() {
    let c = Contador { max: 5, atual: 0 };
    println!("contador chegou em: {}", c.await);
    exemplo_timeout().await;
}
