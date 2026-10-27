use crate::sema::ScopeKind;
use crate::sema::Sema;
use crate::sema::check_command_args_count;

use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_break_or_continue(
        &self,
        command: &CmakeCommand,
    ) -> Result<(), Vec<Diagnostic>> {
        let mut diagnostics: Vec<Diagnostic> = vec![];

        // Check that break and continue statements are used inside a loop scope
        let is_enclosing_loop = self.scopes.iter().find(|&kind| ScopeKind::Loop.eq(kind));
        if is_enclosing_loop.is_none() {
            let message = format!("`{}` outside of loop", command.name);
            let diag = Diagnostic::new(&message, command.start);
            diagnostics.push(diag);
        }

        // Check that break and continue command called with 0 actual arguments (comments ignored)
        const EXPECTED_ARGUMENTS_COUNT: usize = 0;
        if let Err(diagnostic) = check_command_args_count(command, EXPECTED_ARGUMENTS_COUNT) {
            diagnostics.push(diagnostic);
        }

        if diagnostics.is_empty() {
            Ok(())
        } else {
            Err(diagnostics)
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_break_and_continue_outside_loop() {
        let inputs = vec!["continue()", "break()"];

        for input in inputs {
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
            assert!(diagnostics[0].message.contains("outside of loop"));
        }
    }

    #[test]
    fn test_break_and_continue_with_arguments() {
        let inputs = vec!["continue(1)", "break(1)"];

        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let sema_results = sema::run_semantic_analysis(&cmake_module);
            assert!(sema_results.is_err());
            let diagnostics = sema_results.err().unwrap();
            assert_eq!(diagnostics.len(), 2);

            let expected_message = "command expects `0` args, but found `1`";
            assert!(diagnostics[1].message.contains(expected_message));
        }
    }
}
