<h1 align="center">Cmake Guru - Cmake language analyzer</h1></br>

<p align="center">
    <img src="assets/logo.svg" width="20%" height="20%"/>
</p>

<p align="center">
Cmake-Guru designed to be extendable modularized analyzer to provide a syntax, semantic analysis and a linter that can be easily integerated into your
editor or CLI, 
</p>

<p align="center">
  <img alt="Crates.io" src="https://img.shields.io/crates/v/cmake-guru?style=flat-square">
  <img alt="Deps" src="https://deps.rs/repo/github/cmake-guru/cmake-guru/status.svg">
  <img alt="Release" src="https://github.com/cmake-guru/cmake-guru/actions/workflows/release.yml/badge.svg">
  <img alt="Docs" src="https://github.com/cmake-guru/cmake-guru/actions/workflows/docs.yml/badge.svg">
  <img alt="GitHub release" src="https://img.shields.io/github/v/release/cmake-guru/cmake-guru">
  <img alt="GitHub issues" src="https://img.shields.io/github/issues/cmake-guru/cmake-guru">
  <img alt="GitHub" src="https://img.shields.io/github/license/cmake-guru/cmake-guru">
  <img all="Crates.io" src="https://img.shields.io/crates/d/cmake-guru?label=Crates.io%20Downloads">
  <img alt="GitHub all releases" src="https://img.shields.io/github/downloads/cmake-guru/cmake-guru/total">
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/cmake-guru/cmake-guru/master/assets/demo.gif" width="800" alt="CMake Guru Demo">
</p>

# Why Cmake-Guru?

- The parser is implemented using the Red-Green Syntax Tree approtch (Inspired by Roslyn, Swift-syntax and Rust-analyizer)
  to make it easy to recover and report all errors once and also to be able to run other tools on top of broken or incomplete input.

- The linter rules are drawn from other tools and best-practice articles.

- Lexer, Parser, AST, Sema, Linter and LSP are built as librareis that are easy to use/extend in your project.

- Easy to integrate Checker and Linter into your CI tools as well as your editor to provide the same checks.

- All checks and diagnostics are depend only on the static analysis and no need to build any target to get them.

---

### Syntax & Semantic analysis
<p align="center">
  <img src="https://raw.githubusercontent.com/cmake-guru/cmake-guru/master/assets/screenshot_diag.png" width="100%"/>
</p>

### Query file symbols
<p align="center">
  <img src="https://raw.githubusercontent.com/cmake-guru/cmake-guru/master/assets/screenshot_symbols.png" width="100%"/>
</p>

---

### Run check & lint in CLI
<p align="center">
  <img src="https://raw.githubusercontent.com/cmake-guru/cmake-guru/master/assets/screenshot_cli.png" width="100%"/>
</p>

## Use it to check & lint file

### Verify syntax and semantic analysis + linting style

```
cmake-guru verify <file>
cmake-guru verify <file> <config_file>
```

### Check syntax and semantic analysis

```
cmake-guru check <file>
```

### Lint file

```
cmake-guru lint <file>
cmake-guru lint <file> <config_file>
```

### Generate the default config `cmake-guru.toml` file

```
cmake-guru dump-default-config
```

## Use it as language server in your editor.

### - Visual Studio Code
Visual Studio Code plugin: [vscode-cmake-guru](https://github.com/cmake-guru/vscode-cmake-guru)

### - Neovim

```lua
vim.lsp.config("cmake-guru", {
  cmd = { "cmake-guru" },
  filetypes = { "cmake" },
})

vim.lsp.enable("cmake-guru")
```

Integrate with neovim with linter enabled.


```lua
vim.lsp.config("cmake-guru", {
  cmd = { 
    "cmake-guru",
    "--enable-linter"
  },
  filetypes = { "cmake" },
})

vim.lsp.enable("cmake-guru")
```
