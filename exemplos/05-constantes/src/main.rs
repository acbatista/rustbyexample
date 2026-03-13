// Constantes — valores fixos em tempo de compilação

// Constantes são declaradas com `const`, fora ou dentro de funções
// O tipo deve ser sempre anotado explicitamente
const MAX_PONTOS: u32 = 100_000;
const PI: f64 = 3.14159265358979;

fn main() {
    println!("Máximo de pontos: {}", MAX_PONTOS);
    println!("PI ≈ {}", PI);

    // Diferença entre const e static:
    // `static` tem endereço fixo de memória
    static VERSAO: &str = "1.0.0";
    println!("Versão: {}", VERSAO);
}
