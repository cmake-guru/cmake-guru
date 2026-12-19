mod flags;
mod reporter;

use std::error::Error;
use std::fs;
use std::path::Path;
use std::result::Result;

use line_index::LineIndex;

use cmake_guru_config::config_utils;
use cmake_guru_lint::linter;
use cmake_guru_lsp::lsp;
use cmake_guru_sema::sema;
use cmake_guru_syntax::parse_cmake_text;

fn main() -> Result<(), Box<dyn Error + Sync + Send>> {
    let flags = flags::CmakeGuru::from_env_or_exit();
    match flags.subcommand {
        flags::CmakeGuruCmd::LspServer(lsp) => lsp::start_lsp(lsp.enable_linter)?,
        flags::CmakeGuruCmd::Verify(verify) => {
            let file_path_buf = verify.path;
            let content = read_file_content(&file_path_buf)?;

            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let sema_diags = sema::sema(&cmake_script);
            diags.extend(sema_diags);

            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let config = if let Some(config_file_path) = verify.config {
                config_file_path.try_exists()?;
                config_utils::read_cmake_guru_config_file(&config_file_path)?
            } else {
                config_utils::find_cmake_guru_config_file(file_path_buf.as_path())?
            };

            let line_index = LineIndex::new(&content);
            let lint_diags = linter::lint(config.linter_config(), &cmake_script, &line_index);
            diags.extend(lint_diags);

            let file_path = file_path_buf.to_str().unwrap();
            reporter::report_diagnostics(file_path, &content, &diags)?;
        }
        flags::CmakeGuruCmd::Check(check) => {
            let file_path_buf = check.path;
            let content = read_file_content(&file_path_buf)?;

            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let sema_diags = sema::sema(&cmake_script);
            diags.extend(sema_diags);

            let file_path = file_path_buf.to_str().unwrap();
            reporter::report_diagnostics(file_path, &content, &diags)?;
        }
        flags::CmakeGuruCmd::Lint(lint) => {
            let file_path_buf = lint.path;
            let content = read_file_content(&file_path_buf)?;

            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let config = if let Some(config_file_path) = lint.config {
                config_file_path.try_exists()?;
                config_utils::read_cmake_guru_config_file(&config_file_path)?
            } else {
                config_utils::find_cmake_guru_config_file(file_path_buf.as_path())?
            };

            let line_index = LineIndex::new(&content);
            let lint_diags = linter::lint(config.linter_config(), &cmake_script, &line_index);
            diags.extend(lint_diags);

            let file_path = file_path_buf.to_str().unwrap();
            reporter::report_diagnostics(file_path, &content, &diags)?;
        }
        flags::CmakeGuruCmd::Tree(tree) => {
            let file_path_buf = tree.path;
            let content = read_file_content(&file_path_buf)?;

            let (cmake_script, _) = parse_cmake_text(&content);
            println!("{:#?}", cmake_script.syntax())
        }
        flags::CmakeGuruCmd::DumpDefaultConfig(_) => {
            config_utils::dump_cmake_guru_default_config()?;
        }
        flags::CmakeGuruCmd::Version(_) => {
            println!("cmake-guru {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
    };

    Ok(())
}

fn read_file_content(path: &Path) -> Result<String, Box<dyn Error + Sync + Send>> {
    path.try_exists()?;

    let file_path = path.to_str().unwrap();
    let content = fs::read_to_string(file_path)?;

    Ok(content)
}
