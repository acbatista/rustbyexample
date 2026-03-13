// Option<T> — valor que pode ou não existir

fn main() {
    // Option é Some(valor) ou None
    let presente: Option<i32> = Some(42);
    let ausente: Option<i32> = None;

    // unwrap() — obtém o valor (panic se None)
    println!("presente: {}", presente.unwrap());

    // unwrap_or() — valor padrão se None
    println!("ausente: {}", ausente.unwrap_or(0));

    // map() — transforma o valor interno se Some
    let dobrado = presente.map(|x| x * 2);
    println!("dobrado: {:?}", dobrado);

    // if let — extrai o valor se Some
    if let Some(v) = presente {
        println!("valor: {}", v);
    }

    // ? no contexto de Option
    println!("{:?}", achar_primeiro_par(&[1, 3, 5, 4, 7]));
    println!("{:?}", achar_primeiro_par(&[1, 3, 5]));
}

fn primeiro_par(nums: &[i32]) -> Option<i32> {
    nums.iter().find(|&&x| x % 2 == 0).copied()
}

fn achar_primeiro_par(nums: &[i32]) -> Option<String> {
    let par = primeiro_par(nums)?; // retorna None se não encontrar
    Some(format!("primeiro par: {}", par))
}
