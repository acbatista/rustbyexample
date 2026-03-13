// Panic — erros irrecuperáveis

fn main() {
    // assert! causa panic se a condição for falsa
    let x = 2 + 2;
    assert!(x == 4, "matemática está quebrada!");

    // assert_eq! compara dois valores
    assert_eq!(x, 4);

    // unwrap() em None/Err causa panic
    let v: Vec<i32> = vec![1, 2, 3];
    // v[99]; // panic: índice fora dos limites

    // Capturar panic com std::panic::catch_unwind
    let resultado = std::panic::catch_unwind(|| {
        panic!("isto é um panic controlado");
    });
    match resultado {
        Ok(_)  => println!("sem panic"),
        Err(_) => println!("panic capturado!"),
    }

    // panic! direto (comentado para não parar o programa)
    // panic!("mensagem de erro fatal");

    println!("programa continua normalmente");
    let _ = v; // evitar aviso de variável não utilizada
}
