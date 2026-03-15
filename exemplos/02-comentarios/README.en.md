[🇧🇷 Português](README.md) | 🇺🇸 English

# 02 - Comments

Comments are annotations in source code that the compiler completely ignores. In Rust there are four ways to comment: line comments (`//`), block comments (`/* */`), item doc comments (`///`), and module doc comments (`//!`). Doc comments are especially important because they are processed by `cargo doc` to automatically generate HTML documentation.

## Code

```rust
// Comments — how to document code in Rust

// This is a line comment
// Everything after "//" is ignored by the compiler

fn main() {
    // Comment inside a function
    println!("Comments don't appear in the output");

    /* Block comment:
       can span multiple lines */
    println!("But this text appears!");

    // /// is used for documentation (doc comments)
    // //! documents the current module or crate
}

/// This function is documented with a doc comment.
/// Appears in `cargo doc`.
fn _exemplo_documentado() {}
```

## Explanation

- `// text` — line comment; everything after `//` to the end of the line is ignored.
- `/* text */` — block comment; can span multiple lines.
- `/// text` — item doc comment; documents the following function, struct, or module. Processed by `cargo doc`.
- `//! text` — module doc comment; documents the module or crate that contains it.
- `fn _exemplo_documentado()` — the `_` prefix suppresses the unused function warning.

## How to Run

```bash
cargo run
```
