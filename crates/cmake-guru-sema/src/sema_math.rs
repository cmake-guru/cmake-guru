use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeArgument;
use cmake_guru_syntax::ast::CmakeArgumentNode;
use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_math_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc == 0 {
            let message = "`math` expects at least `1` argument, got `0`";
            diagnostics.push(Diagnostic::new(message, command.start_loc));
            return;
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            match argument {
                CmakeArgument::Argument(subcommand, source_loc) => {
                    if !matches!(subcommand.as_str(), "EXPR" | "INCREMENT" | "DECREMENT") {
                        let message = format!(
                            "`math` expects `[EXPR|INCREMENT|DECREMENT]` subcommand, got `{}`",
                            subcommand
                        );
                        diagnostics.push(Diagnostic::new(&message, *source_loc));
                    }
                }
                CmakeArgument::Group(_) => {
                    let message = "`math` expects `[EXPR|INCREMENT|DECREMENT]` subcommand";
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
    fn test_invalid_math_command_with_no_args() {
        let input = "math()";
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
        assert!(diagnostics[0].message.contains("`math` expects at least `1` argument, got `0`"));
    }

    #[test]
    fn test_string_invalid_subcommands() {
        let inputs = vec!["math((EXPR))", "math(PLUS)"];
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
            let message = "`math` expects `[EXPR|INCREMENT|DECREMENT]` subcommand";
            assert!(diagnostics[0].message.contains(message));
        }
    }
}
