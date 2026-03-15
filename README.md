🇧🇷 Português | [🇺🇸 English](README.en.md)

# Rust por Exemplo

**Rust por Exemplo** é um guia prático da linguagem Rust baseado em pequenos exemplos executáveis.

O projeto foi inspirado no famoso [Go by Example](https://gobyexample.com), adaptando o mesmo estilo de ensino para Rust.

## Exemplos

### Introdução
- [01 - Olá Mundo](exemplos/01-ola-mundo)
- [02 - Comentários](exemplos/02-comentarios)
- [03 - Variáveis](exemplos/03-variaveis)
- [04 - Tipos de Dados](exemplos/04-tipos-de-dados)
- [05 - Constantes](exemplos/05-constantes)
- [06 - Shadowing](exemplos/06-shadowing)

### Controle de Fluxo
- [07 - If / Else](exemplos/07-if-else)
- [08 - Match](exemplos/08-match)
- [09 - Loop](exemplos/09-loop)
- [10 - While](exemplos/10-while)
- [11 - For](exemplos/11-for)
- [12 - Break e Continue](exemplos/12-break-continue)

### Estruturas de Dados
- [13 - Arrays](exemplos/13-arrays)
- [14 - Tuplas](exemplos/14-tuplas)
- [15 - Vetores](exemplos/15-vetores)
- [16 - Strings](exemplos/16-strings)
- [17 - HashMap](exemplos/17-hashmap)

### Funções
- [18 - Funções](exemplos/18-funcoes)
- [19 - Parâmetros](exemplos/19-parametros)
- [20 - Retorno de Valores](exemplos/20-retorno)
- [21 - Funções Genéricas](exemplos/21-funcoes-genericas)
- [22 - Closures](exemplos/22-closures)
- [23 - Recursão](exemplos/23-recursao)

### Structs e Enums
- [24 - Structs](exemplos/24-structs)
- [25 - Métodos](exemplos/25-metodos)
- [26 - Enums](exemplos/26-enums)
- [27 - Pattern Matching](exemplos/27-pattern-matching)

### Traits
- [28 - Traits](exemplos/28-traits)
- [29 - Implementações](exemplos/29-implementacoes)
- [30 - Traits Genéricas](exemplos/30-traits-genericas)

### Ownership e Memória
- [31 - Ownership](exemplos/31-ownership)
- [32 - Borrowing](exemplos/32-borrowing)
- [33 - Referências](exemplos/33-referencias)
- [34 - Lifetimes](exemplos/34-lifetimes)

### Tratamento de Erros
- [35 - Option](exemplos/35-option)
- [36 - Result](exemplos/36-result)
- [37 - Propagação de Erro com ?](exemplos/37-propagacao-erro)
- [38 - Panic](exemplos/38-panic)

### Concorrência
- [39 - Threads](exemplos/39-threads)
- [40 - Message Passing](exemplos/40-message-passing)
- [41 - Channels](exemplos/41-channels)
- [42 - Mutex](exemplos/42-mutex)
- [43 - Arc](exemplos/43-arc)

### Async
- [44 - Async / Await](exemplos/44-async-await)
- [45 - Futures](exemplos/45-futures)
- [46 - Tokio Básico](exemplos/46-tokio-basico)

### Organização de Código
- [47 - Modules](exemplos/47-modules)
- [48 - Crates](exemplos/48-crates)
- [49 - Packages](exemplos/49-packages)
- [50 - Cargo](exemplos/50-cargo)

### Avançado
- [51 - Generics Avançado](exemplos/51-generics-avancado)
- [52 - Smart Pointers](exemplos/52-smart-pointers)
- [53 - Box](exemplos/53-box)
- [54 - Rc](exemplos/54-rc)
- [55 - RefCell](exemplos/55-refcell)
- [56 - Unsafe Rust](exemplos/56-unsafe)
- [57 - Macros](exemplos/57-macros)

## Como Executar

Você precisa ter o [Rust](https://rustup.rs) instalado.

```bash
# Executar um exemplo específico
cd exemplos/01-ola-mundo
cargo run

# Verificar se todos os exemplos compilam
for dir in exemplos/*/; do (cd "$dir" && cargo check) || echo "FALHOU: $dir"; done
```

## Como Contribuir

1. Fork o repositório
2. Crie um branch: `git checkout -b minha-contribuicao`
3. Adicione ou melhore um exemplo
4. Abra um Pull Request
