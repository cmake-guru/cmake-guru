use std::error::Error;
use std::fs;

use cmake_guru_lint::linter;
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

            let content = fs::read_to_string(&file_path)?;
            let tokenize_result = lexer::tokenize(&content);
            if let Err(diag) = &tokenize_result {
                eprintln!("{}:{}", file_path.file_name().unwrap().display(), diag);
                std::process::exit(-1);
            }

            let tokens = tokenize_result.unwrap();
            let (cmake_file, syntax_diags) = parser::parse(&tokens);
            for diag in syntax_diags.iter() {
                eprintln!("{}:{}", file_path.file_name().unwrap().display(), diag);
            }

            let sema_diags = sema::sema(&cmake_file);
            for diag in sema_diags.iter() {
                eprintln!("{}:{}", file_path.file_name().unwrap().display(), diag);
            }

            if !syntax_diags.is_empty() || !sema_diags.is_empty() {
                std::process::exit(-1);
            }
        }
        flags::CmakeGuruCmd::Lint(lint) => {
            let file_path = lint.path;
            if !file_path.exists() {
                eprintln!("error: File `{:?}` doesn't exists", file_path);
                std::process::exit(-1);
            }

            let content = fs::read_to_string(&file_path)?;
            let tokenize_result = lexer::tokenize(&content);
            if let Err(diag) = &tokenize_result {
                eprintln!("{}:{}", file_path.file_name().unwrap().display(), diag);
                std::process::exit(-1);
            }

            let tokens = tokenize_result.unwrap();
            let (cmake_file, syntax_diags) = parser::parse(&tokens);
            for diag in syntax_diags.iter() {
                eprintln!("{}:{}", file_path.file_name().unwrap().display(), diag);
            }

            let lint_diags = linter::lint(&cmake_file);
            for diag in lint_diags.iter() {
                eprintln!("{}:{}", file_path.file_name().unwrap().display(), diag);
            }

            if !syntax_diags.is_empty() || !lint_diags.is_empty() {
                std::process::exit(-1);
            }
        }
    };

    Ok(())
}
