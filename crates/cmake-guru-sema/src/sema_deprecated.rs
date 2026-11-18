use crate::sema::Sema;

use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    /// Check and report lint error with hint for deprecated commands
    ///
    /// Source: https://cmake.org/cmake/help/latest/manual/cmake-commands.7.html#deprecated-commands
    pub(crate) fn check_deprecated_commands(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let command_name_lowercase = &command.name().text().to_lowercase();
        match command_name_lowercase.as_str() {
            "build_name" => {
                let hint = "Use the execute_process() command instead.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "exec_program" => {
                let hint = "Use ${CMAKE_SYSTEM} and ${CMAKE_CXX_COMPILER} instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "export_library_dependencies" => {
                let hint = "Use `install(EXPORT)` or `export()` command.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "install_files" => {
                let hint = "Use the `install(FILES)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "install_programs" => {
                let hint = "Use the `install(PROGRAMS)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "install_targets" => {
                let hint = "Use the `install(TARGETS)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "load_command" => {
                let hint = "See CMake Policy `CMP0031`.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "make_directory" => {
                let hint = "Use the `file(MAKE_DIRECTORY)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "output_required_files" => {
                let hint = "See CMake Policy `CMP0032`.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "remove" => {
                let hint = "Use the `list(REMOVE_ITEM)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "subdir_depends" => {
                let hint = "Use the `list(REMOVE_ITEM)` command instead.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "subdirs" => {
                let hint = "Use the `add_subdirectory()` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "use_mangled_mesa" => {
                let hint = "See CMake Policy CMP0030.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "utility_source" => {
                let hint = "See CMake Policy CMP0034.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "variable_requires" => {
                let hint = "See CMake Policy CMP0034.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            "write_file" => {
                let hint = "Use the `file(WRITE)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_deprecated_commands() {
        let inputs = vec![
            "exec_program()",
            "install_files()",
            "install_programs()",
            "install_targets()",
            "make_directory()",
            "remove()",
            "subdirs()",
            "write_file()",
        ];

        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("deprecated since version"));
        }
    }

    #[test]
    fn test_disallowed_commands() {
        let inputs = vec![
            "build_name()",
            "export_library_dependencies()",
            "load_command()",
            "output_required_files()",
            "subdir_depends()",
            "use_mangled_mesa()",
            "utility_source()",
            "variable_requires()",
        ];

        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("disallowed since version"));
        }
    }
}
