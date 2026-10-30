use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeArgument;
use cmake_guru_syntax::ast::CmakeArgumentNode;
use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_include_guard_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc > 1 {
            let message = format!("`include_guard` expects `1` argument, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.start_loc));
            return;
        }

        // If no arg is passed, scope is `VARIABLE` by default
        if argc == 0 {
            return;
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            match argument {
                CmakeArgument::Argument(subcommand, source_loc) => {
                    if !matches!(subcommand.as_str(), "DIRECTORY" | "GLOBAL") {
                        let message = "`include_guard` expects `DIRECTORY` or `GLOBAL` scope";
                        diagnostics.push(Diagnostic::new(message, *source_loc));
                    }
                }
                CmakeArgument::Group(_) => {
                    let message = "`include_guard` expects `DIRECTORY` or `GLOBAL` scope";
                    diagnostics.push(Diagnostic::new(message, command.start_loc));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_include_guard_commands() {
        let inputs = vec![
            "include_guard(GLOBAL, GLOBAL)",
            "include_guard(GLOBAL, GLOBAL, GLOBAL)",
            "include_guard(GLOBAL, GLOBAL, GLOBAL, GLOBAL)",
        ];

        let actual_argc = vec![2, 3, 4];
        for (index, input) in inputs.iter().enumerate() {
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
            let expected_message = format!(
                "`include_guard` expects `1` argument, got `{}`",
                actual_argc[index]
            );
            assert!(diagnostics[0].message.contains(&expected_message));
        }
    }

    #[test]
    fn test_include_guard_subcommands() {
        let inputs = vec!["include_guard(NON_GLOBAL)", "include_guard(NON_DIRECTORY)"];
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
            let expected_message = "`include_guard` expects `DIRECTORY` or `GLOBAL` scope";
            assert!(diagnostics[0].message.contains(&expected_message));
        }
    }
}
