🇧🇷 Português | [🇺🇸 English](README.en.md)

# 38 - Panic

`panic!` representa erros **irrecuperáveis** em Rust — situações que indicam um bug no programa, não uma condição de erro esperada. Quando ocorre um panic, o programa imprime uma mensagem de erro, desfaz a pilha (stack unwinding) e termina. Para verificar invariantes em testes e asserções, usa-se `assert!` e `assert_eq!`. Em situações raras, panics podem ser capturados com `std::panic::catch_unwind`.

## Código

```rust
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
```

## Explicação

- `assert!(x == 4, "mensagem")` — verifica a condição; se falsa, dispara `panic!` com a mensagem fornecida.
- `assert_eq!(x, 4)` — compara dois valores com `==`; em caso de falha, exibe ambos os valores na mensagem de erro.
- `v[99]` — acesso fora dos limites causa `panic` em runtime (comentado para não interromper o exemplo).
- `std::panic::catch_unwind(|| { ... })` — captura um `panic!` dentro da closure e retorna `Result`; uso raro, principalmente em FFI e testes.
- `panic!("mensagem")` — dispara um panic imediatamente com a mensagem fornecida.
- Diferentemente de `Result`, panics não são esperados para erros tratáveis — use `Result` para fluxo de erro normal.

## Como Executar

```bash
cargo run
```
