mod config;
mod flags;
mod reporter;

use std::error::Error;
use std::fs;

use line_index::LineIndex;

use cmake_guru_lint::linter;
use cmake_guru_lsp::lsp;
use cmake_guru_sema::sema;
use cmake_guru_syntax::parse_cmake_text;

use crate::config::dump_cmake_guru_default_config;
use crate::config::find_cmake_guru_config_file;
use crate::config::read_cmake_guru_config_file;

fn main() -> std::result::Result<(), Box<dyn Error + Sync + Send>> {
    let flags = flags::CmakeGuru::from_env_or_exit();
    if flags.version {
        println!("cmake-guru {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    match flags.subcommand {
        flags::CmakeGuruCmd::LspServer(_) => lsp::start_lsp()?,
        flags::CmakeGuruCmd::Verify(verify) => {
            let file_path_buf = verify.path;
            file_path_buf.try_exists()?;

            let file_path = file_path_buf.to_str().unwrap();
            let content = fs::read_to_string(file_path)?;

            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let sema_diags = sema::sema(&cmake_script);
            diags.extend(sema_diags);

            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let config = if let Some(config_file_path) = verify.config {
                config_file_path.try_exists()?;
                read_cmake_guru_config_file(&config_file_path)?
            } else {
                find_cmake_guru_config_file(file_path_buf.as_path())?
            };

            let line_index = LineIndex::new(&content);
            let lint_diags = linter::lint(config.linter_config(), &cmake_script, &line_index);
            diags.extend(lint_diags);

            reporter::report_diagnostics(file_path, &content, &diags)?;
        }
        flags::CmakeGuruCmd::Check(check) => {
            let file_path_buf = check.path;
            file_path_buf.try_exists()?;

            let file_path = file_path_buf.to_str().unwrap();
            let content = fs::read_to_string(file_path)?;

            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let sema_diags = sema::sema(&cmake_script);
            diags.extend(sema_diags);

            reporter::report_diagnostics(file_path, &content, &diags)?;
        }
        flags::CmakeGuruCmd::Lint(lint) => {
            let file_path_buf = lint.path;
            file_path_buf.try_exists()?;

            let file_path = file_path_buf.to_str().unwrap();
            let content = fs::read_to_string(file_path)?;

            let (cmake_script, mut diags) = parse_cmake_text(&content);
            let config = if let Some(config_file_path) = lint.config {
                config_file_path.try_exists()?;
                read_cmake_guru_config_file(&config_file_path)?
            } else {
                find_cmake_guru_config_file(file_path_buf.as_path())?
            };

            let line_index = LineIndex::new(&content);
            let lint_diags = linter::lint(config.linter_config(), &cmake_script, &line_index);
            diags.extend(lint_diags);

            reporter::report_diagnostics(file_path, &content, &diags)?;
        }
        flags::CmakeGuruCmd::DumpDefaultConfig(_) => {
            dump_cmake_guru_default_config()?;
        }
    };

    Ok(())
}
