# cmake-guru-lint

This crate is developed as part of `cmake-guru` project.

cmake-guru-lint is a library that provides linter implementation for Cmake scripts.

## Installation

To add this crate to a project simply run `cargo add cmake-guru-lint`.

### Example

```rust
use cmake_guru_lint::linter;
use cmake_guru_lint::lint_config::LintConfig;

let lint_config = LintConfig::default();
let lint_diags: Vec<Diagnostic> = linter::lint(&lint_config, &cmake_file);
```
