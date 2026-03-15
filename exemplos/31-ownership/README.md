🇧🇷 Português | [🇺🇸 English](README.en.md)

# 31 - Ownership

Ownership (propriedade) é o mecanismo central que torna Rust seguro sem coletor de lixo. As três regras fundamentais são: (1) cada valor tem exatamente um dono; (2) quando o dono sai de escopo, o valor é liberado; (3) ao atribuir um valor de heap a outra variável, a propriedade é **movida** — a variável original se torna inválida. Tipos que implementam o trait `Copy` (como inteiros) são copiados em vez de movidos.

## Código

```rust
// Ownership — o sistema de propriedade do Rust

fn main() {
    // Cada valor tem exatamente um dono
    let s1 = String::from("olá"); // s1 é dono

    // Move: s1 perde a propriedade ao ser atribuído a s2
    let s2 = s1;
    // println!("{}", s1); // ERRO: s1 foi movido!
    println!("s2: {}", s2);

    // Tipos Copy (stack) são copiados automaticamente
    let x = 5;
    let y = x; // x ainda é válido (i32 implementa Copy)
    println!("x={}, y={}", x, y);

    // Clone: cópia profunda explícita (heap)
    let s3 = String::from("mundo");
    let s4 = s3.clone();
    println!("s3={}, s4={}", s3, s4);

    // Ownership em funções: valor é movido ao ser passado
    let s5 = String::from("texto");
    tomar_propriedade(s5);
    // println!("{}", s5); // ERRO: s5 foi movido para a função

    // Para manter a propriedade, retorne o valor
    let s6 = String::from("devolver");
    let s7 = devolver(s6);
    println!("s7: {}", s7);
}

fn tomar_propriedade(s: String) {
    println!("dentro da função: {}", s);
} // s é descartado aqui

fn devolver(s: String) -> String {
    s // retorna a propriedade ao chamador
}
```

## Explicação

- `let s2 = s1` — move a `String`: `s1` é invalidada; tentar usá-la depois resulta em erro de compilação.
- `let y = x` — `i32` implementa `Copy`; uma cópia bit-a-bit é feita; `x` permanece válido.
- `s3.clone()` — cópia profunda explícita no heap; tanto `s3` quanto `s4` são donos independentes.
- `tomar_propriedade(s5)` — a `String` é movida para dentro da função e liberada quando a função termina.
- `fn devolver(s: String) -> String { s }` — transfere a propriedade de volta ao chamador retornando o valor.
- O compilador rastreia propriedade em tempo de compilação, sem overhead em runtime.

## Como Executar

```bash
cargo run
```
