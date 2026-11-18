use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    #[inline]
    pub(crate) fn check_non_target_directives(
        &self,
        command: &Command,
        name_lowercase: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        match name_lowercase {
            "add_compile_definitions" => {
                let message = "Use of non-target directives is not recommended, Consider target_compile_definitions instead.";
                diagnostics.push(Diagnostic::new(message, command.start_loc()));
            }
            "add_compile_options" => {
                let message = "Use of non-target directives is not recommended, Consider target_compile_options instead.";
                diagnostics.push(Diagnostic::new(message, command.start_loc()));
            }
            "add_definitions" => {
                let message = "Use of non-target directives is not recommended, Consider target_compile_definitions, target_compile_options, or target_include_directories instead.";
                diagnostics.push(Diagnostic::new(message, command.start_loc()));
            }
            "add_link_options" => {
                let message = "Use of non-target directives is not recommended, Consider target_link_options instead.";
                diagnostics.push(Diagnostic::new(message, command.start_loc()));
            }
            "include_directories" => {
                let message = "Use of non-target directives is not recommended, Consider target_include_directories instead.";
                diagnostics.push(Diagnostic::new(message, command.start_loc()));
            }
            "link_directories" => {
                let message = "Use of non-target directives is not recommended, Consider target_link_directories instead.";
                diagnostics.push(Diagnostic::new(message, command.start_loc()));
            }
            "link_libraries" => {
                let message = "Use of non-target directives is not recommended, Consider target_link_libraries instead.";
                diagnostics.push(Diagnostic::new(message, command.start_loc()));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::linter;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;
    use line_index::LineIndex;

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
        for input in inputs {
            let line_index = LineIndex::new(input);
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let lint_diags = linter::lint(&cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "Use of non-target directives is not recommended";
            assert!(lint_diags[0].message.contains(message));
        }
    }
}
