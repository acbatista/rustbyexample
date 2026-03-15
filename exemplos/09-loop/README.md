🇧🇷 Português | [🇺🇸 English](README.en.md)

# 09 - Loop

O `loop` cria um laço infinito que só termina quando um `break` é encontrado explicitamente. É a forma mais direta de repetição em Rust quando o número de iterações não é conhecido de antemão. Uma característica poderosa é que o `break` pode carregar um valor de retorno, transformando o `loop` em uma expressão que produz um resultado.

## Código

```rust
// Loop — laço infinito com saída explícita

fn main() {
    let mut contador = 0;

    // `loop` cria um laço infinito
    loop {
        contador += 1;
        println!("contador: {}", contador);

        if contador == 3 {
            break; // sai do loop
        }
    }

    // loop pode retornar um valor via break
    let resultado = loop {
        contador += 1;
        if contador == 6 {
            break contador * 2; // retorna o valor
        }
    };
    println!("resultado do loop: {}", resultado); // 12
}
```

## Explicação

- `loop { ... }` — executa o bloco indefinidamente até encontrar um `break`.
- `contador += 1` — operador de adição e atribuição composta; equivalente a `contador = contador + 1`.
- `break` — interrompe o laço e continua a execução após o `loop`.
- `break contador * 2` — `break` com valor: o laço inteiro avalia para esse valor, que é capturado em `resultado`.
- Quando `contador` chega a 6, `break contador * 2` retorna 12 (6 × 2), que é impresso no final.

## Como Executar

```bash
cargo run
```
