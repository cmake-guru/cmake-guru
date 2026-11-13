# cmake-guru-sema

This crate is developed as part of `cmake-guru` project.

cmake-guru-lint is a library that provides semantic analysis implementation for Cmake scripts.

## Installation

To add this crate to a project simply run `cargo add cmake-guru-sema`.

### Example

```rust
use cmake_guru_sema::sema;

let sema_diags: Vec<Diagnostic> = sema::sema(&cmake_file);
```
