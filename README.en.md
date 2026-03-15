[🇧🇷 Português](README.md) | 🇺🇸 English

# Rust by Example

**Rust by Example** is a hands-on guide to the Rust programming language through small, standalone executable examples.

This project was inspired by the well-known [Go by Example](https://gobyexample.com), adapting the same teaching style for Rust.

## Examples

### Introduction
- [01 - Hello World](exemplos/01-ola-mundo/README.en.md)
- [02 - Comments](exemplos/02-comentarios/README.en.md)
- [03 - Variables](exemplos/03-variaveis/README.en.md)
- [04 - Data Types](exemplos/04-tipos-de-dados/README.en.md)
- [05 - Constants](exemplos/05-constantes/README.en.md)
- [06 - Shadowing](exemplos/06-shadowing/README.en.md)

### Control Flow
- [07 - If / Else](exemplos/07-if-else/README.en.md)
- [08 - Match](exemplos/08-match/README.en.md)
- [09 - Loop](exemplos/09-loop/README.en.md)
- [10 - While](exemplos/10-while/README.en.md)
- [11 - For](exemplos/11-for/README.en.md)
- [12 - Break and Continue](exemplos/12-break-continue/README.en.md)

### Data Structures
- [13 - Arrays](exemplos/13-arrays/README.en.md)
- [14 - Tuples](exemplos/14-tuplas/README.en.md)
- [15 - Vectors](exemplos/15-vetores/README.en.md)
- [16 - Strings](exemplos/16-strings/README.en.md)
- [17 - HashMap](exemplos/17-hashmap/README.en.md)

### Functions
- [18 - Functions](exemplos/18-funcoes/README.en.md)
- [19 - Parameters](exemplos/19-parametros/README.en.md)
- [20 - Return Values](exemplos/20-retorno/README.en.md)
- [21 - Generic Functions](exemplos/21-funcoes-genericas/README.en.md)
- [22 - Closures](exemplos/22-closures/README.en.md)
- [23 - Recursion](exemplos/23-recursao/README.en.md)

### Structs and Enums
- [24 - Structs](exemplos/24-structs/README.en.md)
- [25 - Methods](exemplos/25-metodos/README.en.md)
- [26 - Enums](exemplos/26-enums/README.en.md)
- [27 - Pattern Matching](exemplos/27-pattern-matching/README.en.md)

### Traits
- [28 - Traits](exemplos/28-traits/README.en.md)
- [29 - Implementations](exemplos/29-implementacoes/README.en.md)
- [30 - Generic Traits](exemplos/30-traits-genericas/README.en.md)

### Ownership and Memory
- [31 - Ownership](exemplos/31-ownership/README.en.md)
- [32 - Borrowing](exemplos/32-borrowing/README.en.md)
- [33 - References](exemplos/33-referencias/README.en.md)
- [34 - Lifetimes](exemplos/34-lifetimes/README.en.md)

### Error Handling
- [35 - Option](exemplos/35-option/README.en.md)
- [36 - Result](exemplos/36-result/README.en.md)
- [37 - Error Propagation with ?](exemplos/37-propagacao-erro/README.en.md)
- [38 - Panic](exemplos/38-panic/README.en.md)

### Concurrency
- [39 - Threads](exemplos/39-threads/README.en.md)
- [40 - Message Passing](exemplos/40-message-passing/README.en.md)
- [41 - Channels](exemplos/41-channels/README.en.md)
- [42 - Mutex](exemplos/42-mutex/README.en.md)
- [43 - Arc](exemplos/43-arc/README.en.md)

### Async
- [44 - Async / Await](exemplos/44-async-await/README.en.md)
- [45 - Futures](exemplos/45-futures/README.en.md)
- [46 - Basic Tokio](exemplos/46-tokio-basico/README.en.md)

### Code Organization
- [47 - Modules](exemplos/47-modules/README.en.md)
- [48 - Crates](exemplos/48-crates/README.en.md)
- [49 - Packages](exemplos/49-packages/README.en.md)
- [50 - Cargo](exemplos/50-cargo/README.en.md)

### Advanced
- [51 - Advanced Generics](exemplos/51-generics-avancado/README.en.md)
- [52 - Smart Pointers](exemplos/52-smart-pointers/README.en.md)
- [53 - Box](exemplos/53-box/README.en.md)
- [54 - Rc](exemplos/54-rc/README.en.md)
- [55 - RefCell](exemplos/55-refcell/README.en.md)
- [56 - Unsafe Rust](exemplos/56-unsafe/README.en.md)
- [57 - Macros](exemplos/57-macros/README.en.md)

## How to Run

You need [Rust](https://rustup.rs) installed.

```bash
# Run a specific example
cd exemplos/01-ola-mundo
cargo run

# Check that all examples compile
for dir in exemplos/*/; do (cd "$dir" && cargo check) || echo "FAILED: $dir"; done
```

## How to Contribute

1. Fork the repository
2. Create a branch: `git checkout -b my-contribution`
3. Add or improve an example
4. Open a Pull Request
