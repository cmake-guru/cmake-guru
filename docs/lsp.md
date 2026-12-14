---
icon: lucide/file-scan
title: Cmake-Guru LSP
description: Guide to config and use Cmake-guru LSP
---

CMake-Guru provides language server protocol server that runs syntax & semantic analysis
by default besides common IDE features such as auto complete, goto definitions, symbols,
folding, inlay hints ...etc

# Integrate LSP your favourite editor

=== "Vim/NeoVim"

    You can install and integrate to the editor directly without plugin.

    ``` lua
    vim.lsp.config("cmake-guru", {
      cmd = { 
        "cmake-guru"
      },
      filetypes = { "cmake" },
    })

    vim.lsp.enable("cmake-guru")
    ```

    Run LSP with linter enabled

    ``` lua
    vim.lsp.config("cmake-guru", {
      cmd = { 
        "cmake-guru",
        "--enable-linter"
      },
      filetypes = { "cmake" },
    })

    vim.lsp.enable("cmake-guru")
    ```

=== "Visual Studio Code"

    You can download the Visual Studio Code plugin:

    Repository: [vscode-cmake-guru](https://github.com/cmake-guru/vscode-cmake-guru)
