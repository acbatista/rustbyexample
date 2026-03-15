🇧🇷 Português | [🇺🇸 English](README.en.md)

# 15 - Vetores

Vetores (`Vec<T>`) são arrays dinâmicos que crescem e encolhem em tempo de execução, armazenando seus elementos no heap. São a coleção sequencial mais utilizada em Rust. O acesso por índice com `[]` é rápido, mas causa `panic` se o índice estiver fora dos limites; o método `.get()` é a alternativa segura pois retorna `Option<&T>`.

## Código

```rust
// Vetores — arrays dinâmicos (heap-allocated)

fn main() {
    // Criar vetor vazio e adicionar elementos
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    // Criar com a macro vec!
    let mut frutas = vec!["maçã", "banana", "laranja"];

    // Acessar elemento (retorna referência)
    println!("primeiro: {}", v[0]);

    // get() retorna Option<&T> — mais seguro
    match v.get(10) {
        Some(val) => println!("valor: {}", val),
        None      => println!("índice fora do intervalo"),
    }

    // Remover último elemento
    frutas.pop();
    println!("frutas: {:?}", frutas);

    // Tamanho e capacidade
    println!("len={}, cap={}", v.len(), v.capacity());

    // Iterar
    for n in &v {
        print!("{} ", n);
    }
    println!();
}
```

## Explicação

- `Vec::new()` — cria um vetor vazio; o tipo `Vec<i32>` é necessário aqui porque não há elementos para inferência.
- `v.push(1)` — adiciona um elemento ao final do vetor; pode causar realocação interna de memória.
- `vec!["maçã", "banana", "laranja"]` — macro de conveniência para criar vetores com valores iniciais.
- `v[0]` — acesso direto por índice; produz `panic` se o índice for inválido.
- `v.get(10)` — acesso seguro; retorna `Option<&T>` (sem `panic`).
- `frutas.pop()` — remove e descarta o último elemento.
- `v.len()` — número de elementos armazenados; `v.capacity()` — espaço alocado internamente (pode ser maior que `len`).
- `for n in &v` — iteração por referência; sem o `&`, o vetor seria movido e não poderia mais ser usado.

## Como Executar

```bash
cargo run
```
