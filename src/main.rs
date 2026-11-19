use std::error::Error;
use std::fs;

use line_index::LineIndex;

use cmake_guru_lint::linter;
use cmake_guru_lsp::lsp;
use cmake_guru_sema::sema;
use cmake_guru_syntax::parse_cmake_text;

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
            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let sema_diags = sema::sema(&cmake_script);
            diags.extend(sema_diags);

            if !diags.is_empty() {
                let line_index = LineIndex::new(&content);
                for diag in diags.iter() {
                    let line_col = line_index.line_col(diag.text_range.start());
                    let line_number = line_col.line + 1;
                    let column_number = line_col.col + 1;
                    eprintln!(
                        "{}:{}:{} -> {}",
                        file_path.file_name().unwrap().display(),
                        line_number,
                        column_number,
                        diag.message
                    );
                }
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
            let line_index = LineIndex::new(&content);
            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let lint_diags = linter::lint(&cmake_script, &line_index);
            diags.extend(lint_diags);

            if !diags.is_empty() {
                let line_index = LineIndex::new(&content);
                for diag in diags.iter() {
                    let line_col = line_index.line_col(diag.text_range.start());
                    let line_number = line_col.line + 1;
                    let column_number = line_col.col + 1;
                    eprintln!(
                        "{}:{}:{} -> {}",
                        file_path.file_name().unwrap().display(),
                        line_number,
                        column_number,
                        diag.message
                    );
                }
                std::process::exit(-1);
            }
        }
    };

    Ok(())
}
