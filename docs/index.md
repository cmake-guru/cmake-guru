---
icon: lucide/rocket
---

<p align="center">
  <img src="assets/logo.svg" width="25%" height="25%"/>
</p>

# Get started

Cmake-Guru designed to be extendable modularized analyzer to provide a syntax, semantic analysis and a linter that can be easily integerated into your
editor or CLI,

For full documentation visit [cmake-guru/cmake-guru](https://github.com/cmake-guru/cmake-guru).

---

# Install

Download from [Github releases](https://github.com/cmake-guru/cmake-guru)
or [Crates.io](https://crates.io/crates/cmake-guru)

`cargo install cmake-guru`

---

# Integrate in your favourite editor

### Visual Studio Code

Visual Studio Code plugin: [vscode-cmake-guru](https://github.com/cmake-guru/vscode-cmake-guru)

### Neovim

``` lua
vim.lsp.config("cmake-guru", {
  cmd = { "cmake-guru" },
  filetypes = { "cmake" },
})

vim.lsp.enable("cmake-guru")
```
