// Macros — metaprogramação em Rust

// Macro declarativa com macro_rules!
macro_rules! dizer_ola {
    // Padrão sem argumento
    () => {
        println!("Olá, mundo!");
    };
    // Padrão com um identificador
    ($nome:expr) => {
        println!("Olá, {}!", $nome);
    };
}

// Macro variádica (número variável de argumentos)
macro_rules! criar_vec {
    ($($x:expr),*) => {
        {
            let mut v = Vec::new();
            $(v.push($x);)*
            v
        }
    };
}

// Macro que gera código repetitivo
macro_rules! impl_display_simples {
    ($tipo:ty) => {
        impl std::fmt::Display for $tipo {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "{:?}", self)
            }
        }
    };
}

#[derive(Debug)]
struct Ponto { x: i32, y: i32 }

impl_display_simples!(Ponto);

fn main() {
    dizer_ola!();
    dizer_ola!("Rust");

    let v = criar_vec![1, 2, 3, 4, 5];
    println!("v: {:?}", v);

    // Macros built-in importantes
    println!("linha: {}", line!());       // número da linha
    println!("arquivo: {}", file!());     // nome do arquivo
    println!("coluna: {}", column!());    // coluna

    let p = Ponto { x: 3, y: 7 };
    println!("ponto: {}", p);            // usa nossa macro impl_display_simples!

    // dbg! imprime expressão e valor (útil para debug)
    let a = dbg!(2 + 3);
    println!("a = {}", a);
}
