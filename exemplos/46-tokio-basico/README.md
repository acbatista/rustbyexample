🇧🇷 Português | [🇺🇸 English](README.en.md)

# 46 - Tokio Básico

Tokio é o runtime assíncrono mais utilizado no ecossistema Rust. Ele fornece um executor de futures, utilitários de temporização, I/O assíncrono de arquivos e rede, e a capacidade de lançar tasks concorrentes com `tokio::spawn`. Tasks do Tokio são como threads leves — o runtime as agenda e executa em um pool de threads OS, possibilitando grande concorrência com baixo custo.

## Código

```rust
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
```

## Explicação

- `tokio::spawn(tarefa(i))` — lança uma task assíncrona independente; retorna um `JoinHandle` que pode ser aguardado.
- `h.await.unwrap()` — aguarda a task terminar; `.unwrap()` propaga panic se a task entrou em panic.
- Tasks criadas com `tokio::spawn` executam **concorrentemente**: a tarefa 1 não precisa terminar para a 2 começar.
- `fs::File::create(path).await` — cria um arquivo de forma assíncrona (non-blocking).
- `arquivo.write_all(b"...").await` — escreve bytes no arquivo; `b"..."` é um literal de byte slice.
- `fs::read_to_string(path).await` — lê todo o conteúdo do arquivo como `String`.
- `AsyncWriteExt` — trait de extensão que adiciona métodos de escrita assíncrona ao `File`.

## Como Executar

```bash
cargo run
```
