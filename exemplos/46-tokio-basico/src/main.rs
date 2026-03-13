// Tokio Básico — runtime assíncrono mais popular do Rust

use tokio::fs;
use tokio::io::AsyncWriteExt;
use tokio::time::{sleep, Duration};

// Tarefa assíncrona independente
async fn tarefa(id: u32) {
    println!("tarefa {} iniciou", id);
    sleep(Duration::from_millis(id as u64 * 10)).await;
    println!("tarefa {} terminou", id);
}

// spawn lança tarefas que rodam concorrentemente
async fn exemplo_spawn() {
    let mut handles = vec![];
    for i in 1..=3 {
        handles.push(tokio::spawn(tarefa(i)));
    }
    for h in handles {
        h.await.unwrap();
    }
}

// Operações de arquivo assíncronas
async fn exemplo_arquivo() {
    let mut arquivo = fs::File::create("/tmp/tokio_teste.txt").await.unwrap();
    arquivo.write_all(b"Rust async!\n").await.unwrap();
    let conteudo = fs::read_to_string("/tmp/tokio_teste.txt").await.unwrap();
    println!("arquivo: {}", conteudo.trim());
}

#[tokio::main]
async fn main() {
    exemplo_spawn().await;
    exemplo_arquivo().await;
    println!("concluído");
}
