use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    #[inline]
    pub(crate) fn check_non_target_directives(
        &self,
        command: &CmakeCommand,
        name_lowercase: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if !self.config.check_use_non_target_directive() {
            return;
        }

        match name_lowercase {
            "add_compile_definitions" => {
                let message = "Use of non-target directives is not recommended, Consider target_compile_definitions instead.";
                diagnostics.push(Diagnostic::simple(message, command.text_range()));
            }
            "add_compile_options" => {
                let message = "Use of non-target directives is not recommended, Consider target_compile_options instead.";
                diagnostics.push(Diagnostic::simple(message, command.text_range()));
            }
            "add_definitions" => {
                let message = "Use of non-target directives is not recommended, Consider target_compile_definitions, target_compile_options, or target_include_directories instead.";
                diagnostics.push(Diagnostic::simple(message, command.text_range()));
            }
            "add_link_options" => {
                let message = "Use of non-target directives is not recommended, Consider target_link_options instead.";
                diagnostics.push(Diagnostic::simple(message, command.text_range()));
            }
            "include_directories" => {
                let message = "Use of non-target directives is not recommended, Consider target_include_directories instead.";
                diagnostics.push(Diagnostic::simple(message, command.text_range()));
            }
            "link_directories" => {
                let message = "Use of non-target directives is not recommended, Consider target_link_directories instead.";
                diagnostics.push(Diagnostic::simple(message, command.text_range()));
            }
            "link_libraries" => {
                let message = "Use of non-target directives is not recommended, Consider target_link_libraries instead.";
                diagnostics.push(Diagnostic::simple(message, command.text_range()));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::linter;

    use line_index::LineIndex;
    use pretty_assertions::assert_eq;

    use cmake_guru_config::lint_config::LintConfig;
    use cmake_guru_syntax::parse_cmake_text;

    #[test]
    fn test_lint_non_target_directives() {
        let inputs = vec![
            "add_compile_definitions()",
            "add_compile_options()",
            "add_definitions()",
            "add_link_options()",
            "include_directories()",
            "link_directories()",
            "link_libraries()",
        ];

        let mut config = LintConfig::new_disabled();
        config.enable_use_non_target_directive_check(true);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "Use of non-target directives is not recommended";
            assert!(lint_diags[0].message().contains(message));
        }
    }
}
