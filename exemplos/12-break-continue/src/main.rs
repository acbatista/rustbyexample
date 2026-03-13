// Break e Continue — controle de iteração

fn main() {
    // continue pula para a próxima iteração
    for i in 1..=10 {
        if i % 2 == 0 {
            continue; // pula os pares
        }
        println!("ímpar: {}", i);
    }

    println!("---");

    // break sai do laço imediatamente
    for i in 1..=10 {
        if i == 5 {
            break;
        }
        println!("{}", i);
    }

    // Labels permitem break/continue em loops aninhados
    'externo: for x in 0..3 {
        for y in 0..3 {
            if x == 1 && y == 1 {
                break 'externo; // sai do loop externo
            }
            println!("({}, {})", x, y);
        }
    }
}
