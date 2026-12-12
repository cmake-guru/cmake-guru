---
icon: lucide/rocket
title: Get started
description: Guide to install, integrate and use
---

<p align="center">
  <img src="assets/logo.svg" width="25%" height="25%"/>
</p>

<p align="center">
  Cmake-Guru designed to be extendable modularized analyzer to provide a syntax, semantic analysis and 
  a linter that can be easily integerated into your editor or CLI.
</p>

# Why Cmake-Guru?

- The parser is implemented using the Red-Green Syntax Tree approtch (Inspired by Roslyn, Swift-syntax and Rust-analyizer)
  to make it easy to recover and report all errors once and also to be able to run other tools on top of broken or incomplete input.

- The linter rules are drawn from other tools and best-practice articles.

- Lexer, Parser, AST, Sema, Linter and LSP are built as librareis that are easy to use/extend in your project.

- Easy to integrate Checker and Linter into your CI tools as well as your editor to provide the same checks.

- All checks and diagnostics are depend only on the static analysis and no need to build any target to get them.

---

# Install

Download from [Github releases](https://github.com/cmake-guru/cmake-guru)
or [Crates.io](https://crates.io/crates/cmake-guru)

```
cargo install cmake-guru
```

---

# Integrate in your favourite editor

=== "Vim/NeoVim"

    You can install and integrate to the editor directly without plugin.

    ``` lua
    vim.lsp.config("cmake-guru", {
      cmd = { "cmake-guru" },
      filetypes = { "cmake" },
    })

    vim.lsp.enable("cmake-guru")
    ```

=== "Visual Studio Code"

    You can download the Visual Studio Code plugin:

    Repository: [vscode-cmake-guru](https://github.com/cmake-guru/vscode-cmake-guru)
