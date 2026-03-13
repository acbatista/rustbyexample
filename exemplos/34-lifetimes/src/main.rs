// Lifetimes — tempo de vida de referências

fn main() {
    // O compilador precisa saber que a referência retornada
    // vive pelo menos tanto quanto os parâmetros
    let s1 = String::from("string longa");
    let resultado;
    {
        let s2 = String::from("xyz");
        resultado = maior(&s1, &s2);
        println!("maior: {}", resultado);
    }

    // Struct com lifetime: a referência deve viver mais que a struct
    let novel = String::from("Era uma vez. Um dia...");
    let primeira_frase;
    {
        let i = novel.find('.').unwrap_or(novel.len());
        primeira_frase = &novel[..i];
    }
    println!("primeira frase: {}", primeira_frase);
}

// 'a indica que o retorno vive pelo menos tanto quanto o menor dos parâmetros
fn maior<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
