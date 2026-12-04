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
                let message =
                    format!("`{}` is disallowed since version 3.0", command_name_lowercase);
                let help = Some("Use the execute_process() command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "exec_program" => {
                let message =
                    format!("`{}` is deprecated since version 3.0", command_name_lowercase);
                let help =
                    Some("Use ${CMAKE_SYSTEM} and ${CMAKE_CXX_COMPILER} instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "export_library_dependencies" => {
                let message =
                    format!("`{}` is disallowed since version 3.0", command_name_lowercase);
                let help = Some("Use `install(EXPORT)` or `export()` command.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "install_files" => {
                let message =
                    format!("`{}` is deprecated since version 3.0", command_name_lowercase);
                let help = Some("Use the `install(FILES)` command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "install_programs" => {
                let message =
                    format!("`{}` is deprecated since version 3.0", command_name_lowercase);
                let help = Some("Use the `install(PROGRAMS)` command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "install_targets" => {
                let message =
                    format!("`{}` is deprecated since version 3.0", command_name_lowercase);
                let help = Some("Use the `install(TARGETS)` command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "load_command" => {
                let message =
                    format!("`{}` is disallowed since version 3.0", command_name_lowercase);
                let help = Some("See CMake Policy `CMP0031`.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "make_directory" => {
                let message =
                    format!("`{}` is deprecated since version 3.0", command_name_lowercase);
                let help = Some("Use the `file(MAKE_DIRECTORY)` command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "output_required_files" => {
                let message =
                    format!("`{}` is disallowed since version 3.0", command_name_lowercase);
                let help = Some("See CMake Policy `CMP0032`.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "remove" => {
                let message =
                    format!("`{}` is deprecated since version 3.0", command_name_lowercase);
                let help = Some("Use the `list(REMOVE_ITEM)` command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "subdir_depends" => {
                let message =
                    format!("`{}` is disallowed since version 3.0", command_name_lowercase);
                let help = Some("Use the `list(REMOVE_ITEM)` command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "subdirs" => {
                let message =
                    format!("`{}` is deprecated since version 3.0", command_name_lowercase);
                let help = Some("Use the `add_subdirectory()` command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "use_mangled_mesa" => {
                let message =
                    format!("`{}` is disallowed since version 3.0", command_name_lowercase);
                let help = Some("See CMake Policy CMP0030.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "utility_source" => {
                let message =
                    format!("`{}` is disallowed since version 3.0", command_name_lowercase);
                let help = Some("See CMake Policy `CMP0034.`".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "variable_requires" => {
                let message =
                    format!("`{}` is disallowed since version 3.0", command_name_lowercase);
                let help = Some("See CMake Policy CMP0034.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
            }
            "write_file" => {
                let message =
                    format!("`{}` is deprecated since version 3.0", command_name_lowercase);
                let help = Some("Use the `file(WRITE)` command instead.".to_string());
                let tag = Some(DiagnosticTag::DEPRECATED);
                diagnostics.push(Diagnostic::new(&message, command.text_range(), help, tag));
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
