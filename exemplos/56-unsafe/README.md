🇧🇷 Português | [🇺🇸 English](README.en.md)

# 56 - Unsafe Rust

O bloco `unsafe` em Rust habilita cinco capacidades que o compilador não pode verificar estaticamente: desreferenciar raw pointers, chamar funções `unsafe`, implementar traits `unsafe`, acessar ou modificar statics mutáveis, e acessar campos de unions. O `unsafe` não desativa as verificações normais do compilador — ele apenas concede permissão para essas cinco operações específicas. A boa prática é encapsular código `unsafe` em abstrações seguras.

## Código

```rust
// Unsafe Rust — operações que o compilador não pode verificar

fn main() {
    // unsafe habilita 5 superpoderes:
    // 1. Desreferenciar raw pointers
    // 2. Chamar funções unsafe
    // 3. Implementar traits unsafe
    // 4. Acessar/modificar statics mutáveis
    // 5. Acessar campos de unions

    // 1. Raw pointers: *const T e *mut T
    let x = 5;
    let ptr_const: *const i32 = &x;
    let mut y = 10;
    let ptr_mut: *mut i32 = &mut y;

    unsafe {
        println!("*ptr_const = {}", *ptr_const);
        *ptr_mut = 20;
        println!("*ptr_mut = {}", *ptr_mut);
    }

    // 2. Função unsafe
    unsafe {
        println!("abs(-5) via C: {}", abs(-5));
    }

    // 3. Dividir slice de forma "segura" (mas unsafe internamente)
    let v = [1, 2, 3, 4, 5, 6];
    let (esquerda, direita) = dividir_ao_meio(&v);
    println!("esquerda: {:?}, direita: {:?}", esquerda, direita);
}

// Função externa (FFI — Foreign Function Interface)
extern "C" {
    fn abs(x: i32) -> i32;
}

// Encapsulando unsafe em abstração segura
fn dividir_ao_meio(s: &[i32]) -> (&[i32], &[i32]) {
    let meio = s.len() / 2;
    (&s[..meio], &s[meio..])
}
```

## Explicação

- `*const i32` e `*mut i32` — raw pointers; podem ser nulos, dangling ou não-alinhados; não há garantias de segurança.
- `unsafe { *ptr_const }` — desreferenciar um raw pointer exige bloco `unsafe`; o programador assume a responsabilidade pela validade.
- `*ptr_mut = 20` — escrita via raw pointer mutável dentro de `unsafe`.
- `extern "C" { fn abs(x: i32) -> i32; }` — declara uma função da biblioteca C para uso via FFI (Foreign Function Interface).
- Funções externas são sempre `unsafe` pois Rust não pode verificar sua implementação.
- `fn dividir_ao_meio` — interface pública segura (`safe`) que internamente usa apenas operações seguras de slice; é a forma idiomática de expor funcionalidade que internamente poderia ser `unsafe`.

## Como Executar

```bash
cargo run
```
