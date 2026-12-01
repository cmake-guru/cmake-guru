<h1 align="center">Cmake Guru - Cmake language analyzer</h1></br>

<p align="center">
    <img src="assets/logo.svg" width="20%" height="20%"/>
</p>


<p align="center">
Cmake-Guru designed to be extendable modularized analyzer to provide a syntax, semantic analysis and a linter that can be easily integerated into your
editor or CLI, 
</p>


---

### Syntax & Semantic analysis
<p align="center">
  <img src="assets/screenshot_diag.png" width="100%"/>
</p>


### Query file symbols
<p align="center">
  <img src="assets/screenshot_symbols.png" width="100%"/>
</p>

---

### Run check & lint in CLI
<p align="center">
  <img src="assets/screenshot_cli.png" width="100%"/>
</p>

## Use it to check & lint file

### Check syntax and semantic analysis

`cmake-guru check <file>`

### Lint file

`cmake-guru lint <file>`

### Generate the default config `cmake-guru.toml` file

`cmake-guru dump-default-config <file>`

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
