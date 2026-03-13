// Async / Await — programação assíncrona

use tokio::time::{sleep, Duration};

// Função assíncrona retorna um Future
async fn buscar_dados(id: u32) -> String {
    // Simula operação assíncrona (I/O, rede, etc.)
    sleep(Duration::from_millis(10)).await;
    format!("dados do id {}", id)
}

async fn processar() {
    // await suspende a execução até o Future completar
    let resultado = buscar_dados(1).await;
    println!("{}", resultado);

    // Executar múltiplos Futures simultaneamente
    let (r1, r2, r3) = tokio::join!(
        buscar_dados(1),
        buscar_dados(2),
        buscar_dados(3),
    );
    println!("{}, {}, {}", r1, r2, r3);
}

// tokio::main inicia o runtime assíncrono
#[tokio::main]
async fn main() {
    processar().await;
}
