use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeArgument;
use cmake_guru_syntax::ast::CmakeArgumentNode;
use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_set_property_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc < 2 {
            let message = format!("`set_property` expects at least `2` arguments, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.start_loc));
            return;
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            match argument {
                CmakeArgument::Argument(subcommand, source_loc) => {
                    if !matches!(
                        subcommand.as_str(),
                        "GLOBAL"
                            | "DIRECTORY"
                            | "RULE"
                            | "TARGET"
                            | "FILE_SET"
                            | "SOURCE"
                            | "TEST"
                            | "CACHE"
                            | "INSTALL"
                    ) {
                        let message = format!("invalid scope `{}`", subcommand);
                        diagnostics.push(Diagnostic::new(&message, *source_loc));
                    }
                }
                CmakeArgument::Group(_) => {
                    let message = "invalid scope";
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
    fn test_invalid_set_property_with_no_args() {
        let inputs = vec!["set_property()"];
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
                diagnostics[0]
                    .message
                    .contains("`set_property` expects at least `2` arguments, got `0`")
            );
        }
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_first_scope() {
        let inputs =
            vec!["set_property(A, B)", "set_property(B, B)", "set_property((GLOBAL), (GLOBAL))"];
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
            assert!(diagnostics[0].message.contains("invalid scope"));
        }
    }
}
