// Cargo — gerenciador de pacotes e build system

// Este exemplo demonstra features do Cargo via comentários.
//
// Comandos essenciais:
//   cargo new nome       — cria novo projeto
//   cargo build          — compila
//   cargo run            — compila e executa
//   cargo test           — roda testes
//   cargo check          — verifica sem compilar binário
//   cargo add crate      — adiciona dependência
//   cargo update         — atualiza dependências
//   cargo doc --open     — gera e abre documentação
//   cargo fmt            — formata o código
//   cargo clippy         — linter
//   cargo publish        — publica no crates.io
//
// O Cargo.lock garante builds reproduzíveis (commit em binários, .gitignore em libs)

fn main() {
    // Acessar variáveis de ambiente definidas pelo Cargo
    println!("pacote: {}", env!("CARGO_PKG_NAME"));
    println!("versão: {}", env!("CARGO_PKG_VERSION"));
    println!("perfil: {}",
        if cfg!(debug_assertions) { "debug" } else { "release" });
}
