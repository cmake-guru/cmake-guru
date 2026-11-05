use std::error::Error;
use std::fs;

use cmake_guru_lsp::lsp;
use cmake_guru_sema::sema;
use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;

mod flags;

fn main() -> std::result::Result<(), Box<dyn Error + Sync + Send>> {
    let flags = flags::CmakeGuru::from_env_or_exit();
    if flags.version {
        println!("cmake-guru {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    match flags.subcommand {
        flags::CmakeGuruCmd::LspServer(_) => lsp::start_lsp()?,
        flags::CmakeGuruCmd::Check(check) => {
            let file_path = check.path;
            if !file_path.exists() {
                eprintln!("error: File `{:?}` doesn't exists", file_path);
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
        }
    };

    Ok(())
}
