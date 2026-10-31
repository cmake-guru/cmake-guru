use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;

use cmake_guru_lsp::lsp;
use cmake_guru_sema::sema;
use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;

fn main() -> std::result::Result<(), Box<dyn Error + Sync + Send>> {
    let args: Vec<String> = env::args().collect();
    let argc = args.len();
    if argc < 2 {
        lsp::start_lsp()?;
        return Ok(());
    }

    let command = &args[1];
    if command.eq("check") {
        if argc < 3 {
            eprintln!("error: Expects file path after `check` command");
            eprintln!("usage: cmake-guru check <path>");
            std::process::exit(-1);
        }

        let file_path = Path::new(&args[2]);
        if !file_path.exists() {
            eprintln!("error: File `{}` doesn't exists", args[2]);
            std::process::exit(-1);
        }

        let content = fs::read_to_string(file_path)?;
        let tokenize_result = lexer::tokenize(&content);
        if let Err(error) = &tokenize_result {
            eprintln!("{}", error);
            std::process::exit(-1);
        }

        let tokens = tokenize_result.unwrap();
        let parsr_result = parser::parse(&tokens);
        if let Err(error) = &parsr_result {
            eprintln!("{}", error);
            std::process::exit(-1);
        }

        let cmake_module = parsr_result.unwrap();
        if let Err(diagnostics) = sema::run_semantic_analysis(&cmake_module) {
            for diagnostic in diagnostics.iter() {
                eprintln!("{}", diagnostic);
            }
            std::process::exit(-1);
        }

        return Ok(());
    }

    println!("Unknown command {}", command);
    std::process::exit(-1);
}
