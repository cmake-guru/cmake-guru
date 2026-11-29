# cmake-guru-lsp

This crate is developed as part of `cmake-guru` project.

cmake-guru-lsp is a library that provides languag server protocol implementation for Cmake scripts.

## Installation

To add this crate to a project simply run `cargo add cmake-guru-lsp`.

### Example

```rust
use cmake_guru_lsp::lsp;

let result = lsp::start_lsp();
```
