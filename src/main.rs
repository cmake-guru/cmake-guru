use std::error::Error;
use std::fs;

use line_index::LineIndex;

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

            // TODO: Built it when it needed
            let line_index = LineIndex::new(&content);

            let tokenize_result = lexer::tokenize(&content);
            if let Err(diag) = &tokenize_result {
                let line_col = line_index.line_col(diag.text_range.start());
                eprintln!(
                    "{}:{}:{} -> {}",
                    file_path.file_name().unwrap().display(),
                    line_col.line,
                    line_col.col,
                    diag.message
                );
                std::process::exit(-1);
            }

            let tokens = tokenize_result.unwrap();
            let (cmake_file, syntax_diags) = parser::parse(&tokens);
            for diag in syntax_diags.iter() {
                let line_col = line_index.line_col(diag.text_range.start());
                eprintln!(
                    "{}:{}:{} -> {}",
                    file_path.file_name().unwrap().display(),
                    line_col.line,
                    line_col.col,
                    diag.message
                );
            }

            let sema_diags = sema::sema(&cmake_file);
            for diag in sema_diags.iter() {
                let line_col = line_index.line_col(diag.text_range.start());
                eprintln!(
                    "{}:{}:{} -> {}",
                    file_path.file_name().unwrap().display(),
                    line_col.line,
                    line_col.col,
                    diag.message
                );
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

            // TODO: Built it when it needed
            let line_index = LineIndex::new(&content);
            let tokenize_result = lexer::tokenize(&content);
            if let Err(diag) = &tokenize_result {
                eprintln!("{}:{}", file_path.file_name().unwrap().display(), diag);
                std::process::exit(-1);
            }

            let tokens = tokenize_result.unwrap();
            let (cmake_file, syntax_diags) = parser::parse(&tokens);
            for diag in syntax_diags.iter() {
                let line_col = line_index.line_col(diag.text_range.start());
                eprintln!(
                    "{}:{}:{} -> {}",
                    file_path.file_name().unwrap().display(),
                    line_col.line,
                    line_col.col,
                    diag.message
                );
            }

            let lint_diags = linter::lint(&cmake_file, &line_index);
            for diag in lint_diags.iter() {
                let line_col = line_index.line_col(diag.text_range.start());
                eprintln!(
                    "{}:{}:{} -> {}",
                    file_path.file_name().unwrap().display(),
                    line_col.line,
                    line_col.col,
                    diag.message
                );
            }

            if !syntax_diags.is_empty() || !lint_diags.is_empty() {
                std::process::exit(-1);
            }
        }
    };

    Ok(())
}
