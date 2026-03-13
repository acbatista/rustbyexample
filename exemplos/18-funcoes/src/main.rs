// Funções — definição e chamada

fn main() {
    // Chamar função simples
    saudacao();

    // Funções podem ser definidas após o uso
    let resultado = soma(3, 4);
    println!("3 + 4 = {}", resultado);
}

// Função sem retorno (retorna implicitamente ())
fn saudacao() {
    println!("Olá da função saudacao!");
}

// Parâmetros com tipo obrigatório; -> tipo para retorno
fn soma(a: i32, b: i32) -> i32 {
    // A última expressão sem ; é o valor de retorno
    a + b
}
