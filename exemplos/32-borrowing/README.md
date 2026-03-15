🇧🇷 Português | [🇺🇸 English](README.en.md)

# 32 - Borrowing

Borrowing (empréstimo) permite usar um valor sem tomar sua propriedade, por meio de referências. O compilador aplica duas regras em tempo de compilação: (1) pode haver qualquer número de referências imutáveis simultâneas (`&T`); (2) pode haver no máximo uma referência mutável (`&mut T`) por vez, e nenhuma imutável ao mesmo tempo. Essas regras eliminam data races em tempo de compilação.

## Código

```rust
// Borrowing — empréstimo de referências

fn main() {
    let s = String::from("Rust");

    // Empréstimo imutável: múltiplas referências simultâneas são OK
    let r1 = &s;
    let r2 = &s;
    println!("r1: {}, r2: {}", r1, r2);

    // Empréstimo mutável: apenas uma referência mutável por vez
    let mut texto = String::from("Olá");
    {
        let r_mut = &mut texto;
        r_mut.push_str(", Rust!");
    } // r_mut sai de escopo aqui
    println!("{}", texto);

    // Regra: não pode ter ref mutável e imutável ao mesmo tempo
    // let r_imut = &texto;
    // let r_mut2 = &mut texto; // ERRO!

    // Funções com borrowing
    let tam = calcular_tamanho(&texto);
    println!("'{}' tem {} bytes", texto, tam);
}

fn calcular_tamanho(s: &String) -> usize {
    s.len() // s é devolvida automaticamente ao fim da função
}
```

## Explicação

- `let r1 = &s` — cria uma referência imutável; `s` continua sendo o dono; várias referências imutáveis simultâneas são permitidas.
- `let r_mut = &mut texto` — referência mutável; enquanto `r_mut` existir, nenhuma outra referência a `texto` pode existir.
- O bloco `{ ... }` limita o escopo de `r_mut`; ao fechar `}`, a referência é liberada e `texto` pode ser usado novamente.
- `r_mut.push_str(", Rust!")` — modifica a string original através da referência mutável.
- `calcular_tamanho(&texto)` — empresta `texto` à função; após o retorno, `texto` ainda pode ser usado.
- `fn calcular_tamanho(s: &String) -> usize` — recebe uma referência; Rust libera o empréstimo automaticamente ao fim da função.

## Como Executar

```bash
cargo run
```
