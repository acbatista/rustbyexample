🇧🇷 Português | [🇺🇸 English](README.en.md)

# 34 - Lifetimes

Lifetimes (tempos de vida) são anotações que informam ao compilador por quanto tempo uma referência é válida, prevenindo referências pendentes (dangling pointers). Na maioria dos casos, o compilador infere os lifetimes automaticamente (elision rules). Anotações explícitas com `'a` são necessárias quando o compilador não consegue determinar sozinho qual referência de entrada determina o tempo de vida da referência de saída.

## Código

```rust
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
```

## Explicação

- `fn maior<'a>(x: &'a str, y: &'a str) -> &'a str` — o parâmetro de lifetime `'a` indica que o retorno viverá pelo menos tanto quanto a menor das duas referências de entrada.
- Sem a anotação `'a`, o compilador não saberia a qual dos parâmetros (`x` ou `y`) o retorno está vinculado.
- `resultado = maior(&s1, &s2)` — o compilador verifica que `resultado` não é usado após `s2` sair de escopo.
- `novel.find('.')` — busca o índice do primeiro `.`; retorna `Option<usize>`.
- `unwrap_or(novel.len())` — se não encontrar ponto, usa o comprimento total como índice.
- Lifetimes são verificados em tempo de compilação; não há custo em runtime.

## Como Executar

```bash
cargo run
```
