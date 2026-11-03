use crate::sema::Sema;

use cmake_guru_syntax::ast::{CmakeArgument, CmakeArgumentNode, CmakeCommand};
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_diagnostic_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc == 0 {
            let message =
                format!("`cmake_diagnostic` expects at least `1` argument, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.start_loc));
            return;
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            match argument {
                CmakeArgument::Argument(subcommand, source_loc) => {
                    if !matches!(
                        subcommand.as_str(),
                        "SET" | "GET" | "PUSH" | "POP" | "PROMOTE" | "DEMOTE"
                    ) {
                        let message = format!("unexpected first argument `{}`", subcommand);
                        diagnostics.push(Diagnostic::new(&message, *source_loc));
                    }

                    if matches!(subcommand.as_str(), "PUSH" | "POP") && argc > 1 {
                        let message = format!(
                            "cmake_diagnostic({}) expect no addtional arguments other than the {}",
                            subcommand, subcommand
                        );
                        diagnostics.push(Diagnostic::new(&message, *source_loc));
                    }
                }
                CmakeArgument::Group(_) => {
                    let message = "unexpected first argument";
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
    fn test_invalid_cmake_diagnostic_commands_with_no_args() {
        let inputs = vec!["cmake_diagnostic()"];
        let actual_argc = vec![0];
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
                "`cmake_diagnostic` expects at least `1` argument, got `{}`",
                actual_argc[index]
            );
            assert!(diagnostics[0].message.contains(&expected_message));
        }
    }

    #[test]
    fn test_invalid_cmake_diagnostic_invalid_first_argument() {
        let inputs = vec!["cmake_diagnostic(A)", "cmake_diagnostic(B)", "cmake_diagnostic((POP))"];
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
            assert!(diagnostics[0].message.contains("unexpected first argument"));
        }
    }

    #[test]
    fn test_invalid_cmake_diagnostic_invalid_extra_arguments_after_push_pop() {
        let inputs = vec!["cmake_diagnostic(PUSH 1)", "cmake_diagnostic(POP 1)"];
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
            assert!(
                diagnostics[0].message.contains("expect no addtional arguments other than the")
            );
        }
    }
}
