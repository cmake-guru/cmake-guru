# cmake-guru-syntax

This crate is developed as part of `cmake-guru` project.

cmake-guru-syntax is a library that contains syntax kinds, lexer and resilient parser for Cmake.

## Installation

To add this crate to a project simply run `cargo add cmake-guru-syntax`.

### Example

```rust
use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;

let tokenize_result = lexer::tokenize(&content);
if let Err(error) = &tokenize_result {
    eprintln!("{}", error);
    std::process::exit(-1);
}

let tokens = tokenize_result.unwrap();
let (cmake_file, syntax_diags) = parser::parse(&tokens);
```
