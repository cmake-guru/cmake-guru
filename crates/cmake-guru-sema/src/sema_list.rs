use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeArgument;
use cmake_guru_syntax::ast::CmakeArgumentNode;
use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_list_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc < 2 {
            let message = format!("`list` expects at least `2` arguments, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.start_loc));
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            match argument {
                CmakeArgument::Argument(subcommand, source_loc) => {
                    if !matches!(
                        subcommand.as_str(),
                        "LENGTH"
                            | "GET"
                            | "APPEND"
                            | "PREPEND"
                            | "POP_BACK"
                            | "POP_FRONT"
                            | "FIND"
                            | "INSERT"
                            | "JOIN"
                            | "REMOVE_AT"
                            | "REMOVE_ITEM"
                            | "REMOVE_DUPLICATES"
                            | "TRANSFORM"
                            | "SORT"
                            | "SUBLIST"
                            | "REVERSE"
                            | "FILTER"
                    ) {
                        let message = "unexpected subcommand for `list` command";
                        diagnostics.push(Diagnostic::new(message, *source_loc));
                    }
                }
                CmakeArgument::Group(_) => {
                    let message = "unexpected subcommand for `list` command";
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
    fn test_invalid_list_command_with_no_args() {
        let inputs = vec!["list()"];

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
            let expected_message =
                format!("`list` expects at least `2` arguments, got `{}`", actual_argc[index]);
            assert!(diagnostics[0].message.contains(&expected_message));
        }
    }

    #[test]
    fn test_invalid_list_command_with_invalid_subcommand() {
        let inputs = vec!["list((LENGTH), a, c)", "list(true, a, c)", "list(sort, a, c)"];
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
            assert!(diagnostics[0].message.contains("unexpected subcommand for `list` command"));
        }
    }
}
