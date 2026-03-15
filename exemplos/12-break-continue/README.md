🇧🇷 Português | [🇺🇸 English](README.en.md)

# 12 - Break e Continue

`break` e `continue` permitem controlar o fluxo dentro de laços. O `continue` pula para a próxima iteração sem executar o restante do corpo, enquanto `break` interrompe o laço imediatamente. Um recurso exclusivo de Rust são os **labels** (rótulos): em laços aninhados, é possível nomear o laço externo e usar `break 'label` ou `continue 'label` para agir diretamente sobre ele, sem precisar de flags auxiliares.

## Código

```rust
// Break e Continue — controle de iteração

fn main() {
    // continue pula para a próxima iteração
    for i in 1..=10 {
        if i % 2 == 0 {
            continue; // pula os pares
        }
        println!("ímpar: {}", i);
    }

    println!("---");

    // break sai do laço imediatamente
    for i in 1..=10 {
        if i == 5 {
            break;
        }
        println!("{}", i);
    }

    // Labels permitem break/continue em loops aninhados
    'externo: for x in 0..3 {
        for y in 0..3 {
            if x == 1 && y == 1 {
                break 'externo; // sai do loop externo
            }
            println!("({}, {})", x, y);
        }
    }
}
```

## Explicação

- `continue` — descarta o restante do corpo do laço e avança para a próxima iteração; aqui pula os números pares.
- `break` — encerra o laço imediatamente; no segundo `for`, para ao atingir `i == 5`.
- `'externo: for x in 0..3` — declara um label `'externo` para o laço mais externo. Labels sempre começam com `'`.
- `break 'externo` — interrompe diretamente o laço rotulado como `'externo`, saindo dos dois laços de uma vez.
- Sem labels, um `break` dentro do `for y` afetaria apenas o laço interno.

## Como Executar

```bash
cargo run
```
