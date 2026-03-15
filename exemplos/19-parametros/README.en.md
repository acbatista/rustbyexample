[🇧🇷 Português](README.md) | 🇺🇸 English

# 19 - Parameters

How values are passed to functions in Rust is directly tied to the ownership system. Simple types that implement `Copy` (like integers) are automatically copied. For heap types like `String` and `Vec`, you must pass a reference (`&`) to borrow without transferring ownership, or a mutable reference (`&mut`) when the function needs to modify the value.

## Code

```rust
// Parameters — passing values to functions

fn main() {
    // Pass by value (copies simple types)
    let x = 5;
    dobrar_valor(x);
    println!("x is still {}", x); // x didn't change

    // Pass by immutable reference
    let texto = String::from("Rust");
    imprimir_tamanho(&texto);
    println!("texto still exists: {}", texto);

    // Pass by mutable reference
    let mut v = vec![1, 2, 3];
    adicionar_elemento(&mut v);
    println!("vector: {:?}", v);
}

fn dobrar_valor(n: i32) {
    println!("double: {}", n * 2);
}

fn imprimir_tamanho(s: &String) {
    println!("length: {}", s.len());
}

fn adicionar_elemento(v: &mut Vec<i32>) {
    v.push(42);
}
```

## Explanation

- `dobrar_valor(x)` — `i32` implements `Copy`, so a copy is passed; `x` remains valid after the call.
- `imprimir_tamanho(&texto)` — the `&` borrows `texto` to the function without transferring ownership; `texto` is still valid afterwards.
- `fn imprimir_tamanho(s: &String)` — the parameter `s` is an immutable reference; the function can read but not modify.
- `adicionar_elemento(&mut v)` — passes a mutable reference; the function can modify the original vector.
- `fn adicionar_elemento(v: &mut Vec<i32>)` — declares that the parameter is a mutable reference to a `Vec<i32>`.

## How to Run

```bash
cargo run
```
