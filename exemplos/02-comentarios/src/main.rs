// Comentários — como documentar código em Rust

// Este é um comentário de linha
// Tudo após "//" é ignorado pelo compilador

fn main() {
    // Comentário dentro de uma função
    println!("Comentários não aparecem na saída");

    /* Comentário de bloco:
       pode ocupar múltiplas linhas */
    println!("Mas este texto aparece!");

    // /// é usado para documentação (doc comments)
    // //! documenta o módulo ou crate atual
}

/// Esta função está documentada com doc comment.
/// Aparece no `cargo doc`.
fn _exemplo_documentado() {}
