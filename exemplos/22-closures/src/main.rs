// Closures — funções anônimas que capturam o ambiente

fn main() {
    // Closure simples
    let somar_um = |x| x + 1;
    println!("somar_um(5) = {}", somar_um(5));

    // Closure com tipos anotados
    let multiplicar = |x: i32, y: i32| -> i32 { x * y };
    println!("3 * 4 = {}", multiplicar(3, 4));

    // Closure capturando variável do ambiente (por referência)
    let base = 10;
    let adicionar_base = |x| x + base;
    println!("5 + base = {}", adicionar_base(5));

    // Closures com iteradores
    let numeros = vec![1, 2, 3, 4, 5];
    let dobrados: Vec<i32> = numeros.iter().map(|&x| x * 2).collect();
    println!("dobrados: {:?}", dobrados);

    let pares: Vec<&i32> = numeros.iter().filter(|&&x| x % 2 == 0).collect();
    println!("pares: {:?}", pares);

    // Closure como parâmetro (Fn, FnMut, FnOnce)
    aplicar(5, |x| println!("aplicando: {}", x * x));
}

fn aplicar<F: Fn(i32)>(valor: i32, f: F) {
    f(valor);
}
