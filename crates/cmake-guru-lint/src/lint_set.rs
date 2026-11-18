use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    #[inline]
    pub(crate) fn check_set_command(&self, command: &Command, diagnostics: &mut Vec<Diagnostic>) {
        let argc = command.arguments().count();
        if argc == 1 {
            let message = "use `unset` to reset variable";
            diagnostics.push(Diagnostic::new(message, command.start_loc()));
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
    fn test_lint_set_with_one_variable() {
        let inputs = vec!["set(a)", "set(${A})"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let lint_diags = linter::lint(&cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "use `unset` to reset variable";
            assert!(lint_diags[0].message.eq(message));
        }
    }
}
