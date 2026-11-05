use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_enable_testing_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc != 0 {
            diagnostics
                .push(Diagnostic::new("`enable_testing` requires 0 arguments", command.start_loc));
            return;
        }

        // This command should be invoked in the top-level source directory
        // sbecause ctest(1) expects to find a test file in the top-level build directory.
        let is_file_scope = self.scopes.is_empty();
        if !is_file_scope {
            let message = "`enable_testing` should be invoked in the top-level source directory";
            diagnostics.push(Diagnostic::new(message, command.start_loc));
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
        let parser_result = parser::parse(&tokens);
        assert!(parser_result.is_ok());
        let cmake_module = parser_result.unwrap();
        let sema_results = sema::run_semantic_analysis(&cmake_module);
        assert!(sema_results.is_err());
        let diagnostics = sema_results.err().unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("`enable_testing` requires 0 arguments"));
    }

    #[test]
    fn test_invalid_enable_testing_scope() {
        let input = "function(foo) enable_testing() endfunction()";
        let tokens_result = lexer::tokenize(input);
        assert!(tokens_result.is_ok());
        let tokens = tokens_result.unwrap();
        let parser_result = parser::parse(&tokens);
        assert!(parser_result.is_ok());
        let cmake_module = parser_result.unwrap();
        let sema_results = sema::run_semantic_analysis(&cmake_module);
        assert!(sema_results.is_err());
        let diagnostics = sema_results.err().unwrap();
        assert_eq!(diagnostics.len(), 1);
        let message = "`enable_testing` should be invoked in the top-level source directory";
        assert!(diagnostics[0].message.eq(&message));
    }
}
