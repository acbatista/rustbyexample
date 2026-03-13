// Packages — pacotes gerenciados pelo Cargo

// Um package contém um ou mais crates e um Cargo.toml.
//
// Regras:
// - Máximo 1 crate de biblioteca (src/lib.rs)
// - Quantas crates binárias quiser (src/main.rs e src/bin/*.rs)
//
// Estrutura típica:
//   meu-pacote/
//   ├── Cargo.toml
//   ├── src/
//   │   ├── main.rs      ← crate binária principal
//   │   ├── lib.rs       ← crate de biblioteca (opcional)
//   │   └── bin/
//   │       └── outro.rs ← crate binária adicional
//   └── tests/
//       └── integracao.rs

fn main() {
    println!("Este é o binário principal do package.");
    println!("Execute: cargo run");
    println!("Para listar binários: cargo build --bins");
}
