use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::{Diagnostic, DiagnosticTag};
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Sema<'a> {
    /// Check and report lint error with hint for deprecated commands
    ///
    /// Source: https://cmake.org/cmake/help/latest/manual/cmake-commands.7.html#deprecated-commands
    pub(crate) fn check_deprecated_commands(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let command_name_lowercase = &command.name().text().to_lowercase();

        // Only builtin command are deprecated or removed, not user defined command
        if self.scope_context.get_signature(command_name_lowercase).is_some() {
            return;
        }

        match command_name_lowercase.as_str() {
            "build_name" => {
                let hint = "Use the execute_process() command instead.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "exec_program" => {
                let hint = "Use ${CMAKE_SYSTEM} and ${CMAKE_CXX_COMPILER} instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "export_library_dependencies" => {
                let hint = "Use `install(EXPORT)` or `export()` command.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "install_files" => {
                let hint = "Use the `install(FILES)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "install_programs" => {
                let hint = "Use the `install(PROGRAMS)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "install_targets" => {
                let hint = "Use the `install(TARGETS)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "load_command" => {
                let hint = "See CMake Policy `CMP0031`.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "make_directory" => {
                let hint = "Use the `file(MAKE_DIRECTORY)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "output_required_files" => {
                let hint = "See CMake Policy `CMP0032`.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "remove" => {
                let hint = "Use the `list(REMOVE_ITEM)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "subdir_depends" => {
                let hint = "Use the `list(REMOVE_ITEM)` command instead.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "subdirs" => {
                let hint = "Use the `add_subdirectory()` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "use_mangled_mesa" => {
                let hint = "See CMake Policy CMP0030.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "utility_source" => {
                let hint = "See CMake Policy CMP0034.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "variable_requires" => {
                let hint = "See CMake Policy CMP0034.";
                let message = format!(
                    "`{}` is disallowed since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            "write_file" => {
                let hint = "Use the `file(WRITE)` command instead.";
                let message = format!(
                    "`{}` is deprecated since version 3.0, {}",
                    command_name_lowercase, hint
                );
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), tag));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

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
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("deprecated since version"));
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
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("disallowed since version"));
        }
    }
}
