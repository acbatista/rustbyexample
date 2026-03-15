🇧🇷 Português | [🇺🇸 English](README.en.md)

# 13 - Arrays

Arrays em Rust são coleções de tamanho fixo e tipo homogêneo, alocadas na pilha (stack). O tamanho faz parte do tipo: `[i32; 5]` e `[i32; 10]` são tipos distintos e incompatíveis. Por serem armazenados na stack e implementarem o trait `Copy`, arrays de tipos copiáveis são copiados automaticamente por atribuição, sem necessidade de `.clone()`.

## Código

```rust
// Arrays — coleções de tamanho fixo e tipo único

fn main() {
    // Array com tipo e tamanho anotados: [tipo; tamanho]
    let numeros: [i32; 5] = [1, 2, 3, 4, 5];

    // Acessar elementos pelo índice
    println!("primeiro: {}", numeros[0]);
    println!("último: {}", numeros[4]);

    // Tamanho do array
    println!("tamanho: {}", numeros.len());

    // Inicializar com o mesmo valor
    let zeros = [0; 10]; // dez zeros
    println!("zeros: {:?}", zeros);

    // Iterar
    for n in &numeros {
        print!("{} ", n);
    }
    println!();

    // Arrays são copiados por valor (stack-allocated)
    let copia = numeros;
    println!("cópia: {:?}", copia);
}
```

## Explicação

- `[i32; 5]` — tipo array: elementos do tipo `i32` e tamanho fixo de 5.
- `numeros[0]` — acesso por índice; índices fora dos limites causam `panic` em runtime.
- `numeros.len()` — retorna o número de elementos; para arrays, é sempre o tamanho declarado.
- `[0; 10]` — sintaxe de inicialização repetida: cria um array de 10 elementos todos iguais a `0`.
- `{:?}` — formato de debug, útil para imprimir arrays e outras coleções diretamente.
- `for n in &numeros` — itera por referência para não mover o array; `print!` (sem `ln`) não adiciona quebra de linha.
- `let copia = numeros` — como `i32` implementa `Copy`, toda a estrutura do array é copiada automaticamente.

## Como Executar

```bash
cargo run
```
