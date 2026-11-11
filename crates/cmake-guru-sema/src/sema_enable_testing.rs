use crate::sema::Sema;

use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_enable_testing_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc != 0 {
            let diag =
                Diagnostic::new("`enable_testing` requires 0 arguments", command.name().loc());
            diagnostics.push(diag);
            return;
        }

        // This command should be invoked in the top-level source directory
        // sbecause ctest(1) expects to find a test file in the top-level build directory.
        if !self.scope_context.is_file_scope() {
            let message = "`enable_testing` should be invoked in the top-level source directory";
            diagnostics.push(Diagnostic::new(message, command.name().loc()));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_enable_testing_arguments() {
        let input = "enable_testing(true)";
        let tokens_result = lexer::tokenize(input);
        assert!(tokens_result.is_ok());
        let tokens = tokens_result.unwrap();
        let (cmake_script, syntax_diags) = parser::parse(&tokens);
        assert!(syntax_diags.is_empty());
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert!(sema_diags[0].message.contains("`enable_testing` requires 0 arguments"));
    }

    #[test]
    fn test_invalid_enable_testing_scope() {
        let input = "function(foo) enable_testing() endfunction()";
        let tokens_result = lexer::tokenize(input);
        assert!(tokens_result.is_ok());
        let tokens = tokens_result.unwrap();
        let (cmake_script, syntax_diags) = parser::parse(&tokens);
        assert!(syntax_diags.is_empty());
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        let message = "`enable_testing` should be invoked in the top-level source directory";
        assert!(sema_diags[0].message.eq(&message));
    }
}
