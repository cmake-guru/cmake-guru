use crate::scope::ALL_SCOPES_KINDS;
use crate::scope::ScopeKind;
use crate::sema::Sema;
use crate::sema::check_command_args_count;

use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_and_match_blocks(
        &mut self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let command_name_lowercase = &command.name.to_lowercase();
        let command_name = command_name_lowercase.as_str();

        for scope_kind in ALL_SCOPES_KINDS.iter() {
            // Track scope open command
            if command_name == scope_kind.open_command_name() {
                self.scopes.push(*scope_kind);
                self.scope_source_locs.push(command.start_loc);
                return;
            }

            // Check scope close command
            if command_name == scope_kind.close_command_name() {
                // If the enclosing command is called in global scope.
                if self.scopes.is_empty() {
                    let message = format!(
                        "Calling `{}()` in global scope",
                        scope_kind.close_command_name(),
                    );
                    diagnostics.push(Diagnostic::new(&message, command.start_loc));
                    return;
                }

                let has_unexpected_parent = self.scopes.last().unwrap().ne(scope_kind);
                if has_unexpected_parent {
                    let message = format!(
                        "Calling `{}()` command outside direct inclosing {} command",
                        scope_kind.close_command_name(),
                        scope_kind.open_command_name()
                    );
                    diagnostics.push(Diagnostic::new(&message, command.start_loc));
                    return;
                }

                self.scopes.pop();
                self.scope_source_locs.pop();
                return;
            }
        }
    }

    pub(crate) fn check_closed_blocks(&mut self, diagnostics: &mut Vec<Diagnostic>) {
        for (index, scope_kind) in self.scopes.iter().enumerate() {
            let loc = self.scope_source_locs[index];
            let message = format!(
                "Missing `{}()` command for `{}` command",
                scope_kind.close_command_name(),
                scope_kind.open_command_name()
            );
            diagnostics.push(Diagnostic::new(&message, loc));
        }
    }

    pub(crate) fn check_break_or_continue_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        // Check that break and continue statements are used inside a loop scope
        if !self.has_enclosing_loop() {
            let message = format!("`{}` outside of loop", command.name);
            let diag = Diagnostic::new(&message, command.start_loc);
            diagnostics.push(diag);
        }

        // Check that break and continue command called with 0 actual arguments (comments ignored)
        const EXPECTED_ARGUMENTS_COUNT: usize = 0;
        if let Err(diagnostic) = check_command_args_count(command, EXPECTED_ARGUMENTS_COUNT) {
            diagnostics.push(diagnostic);
        }
    }

    fn has_enclosing_loop(&self) -> bool {
        self.scopes
            .iter()
            .find(|&kind| matches!(kind, ScopeKind::While | ScopeKind::Foreach))
            .is_some()
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_end_command_for_scopes() {
        let inputs = vec!["function()", "block()", "if()", "while()", "foreach()"];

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
            assert!(diagnostics[0].message.contains("Missing"));
        }
    }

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
