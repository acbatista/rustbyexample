// Propagação de Erro com ? — simplificando o tratamento

use std::fs;
use std::io;
use std::num::ParseIntError;

// Tipo de erro personalizado combinando múltiplos erros
#[derive(Debug)]
enum MeuErro {
    Io(io::Error),
    Parse(ParseIntError),
}

impl From<io::Error> for MeuErro {
    fn from(e: io::Error) -> MeuErro { MeuErro::Io(e) }
}

impl From<ParseIntError> for MeuErro {
    fn from(e: ParseIntError) -> MeuErro { MeuErro::Parse(e) }
}

// O operador ? retorna Err automaticamente se a operação falhar
fn ler_e_somar(path: &str) -> Result<i32, MeuErro> {
    let conteudo = fs::read_to_string(path)?; // propaga io::Error
    let numero: i32 = conteudo.trim().parse()?; // propaga ParseIntError
    Ok(numero + 1)
}

fn main() {
    match ler_e_somar("numero.txt") {
        Ok(n)  => println!("resultado: {}", n),
        Err(e) => println!("erro: {:?}", e),
    }

    // Forma compacta com unwrap_or_else
    let r = ler_e_somar("inexistente.txt").unwrap_or_else(|_| -1);
    println!("com fallback: {}", r);
}
