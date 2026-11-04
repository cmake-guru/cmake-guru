use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeArgument;
use cmake_guru_syntax::ast::CmakeArgumentNode;
use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_path_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc < 2 {
            let message = "`cmake_path` expects at least `2` argument";
            diagnostics.push(Diagnostic::new(message, command.start_loc));
            return;
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            if let CmakeArgument::Argument(subcommand, source_loc) = argument {
                if !is_valid_cmake_path_subcommand(subcommand) {
                    let message = format!("unexpected `cmake_path` subcommand `{}`", subcommand);
                    diagnostics.push(Diagnostic::new(&message, *source_loc));
                }
            } else {
                let message = "unexpected `cmake_path` subcommand";
                diagnostics.push(Diagnostic::new(message, command.start_loc));
            }
        }
    }
}

#[inline]
fn is_valid_cmake_path_subcommand(subcommand: &str) -> bool {
    matches!(
        subcommand,
        "GET"
            | "SET"
            | "APPEND"
            | "APPEND_STRING"
            | "REMOVE_FILENAME"
            | "REPLACE_FILENAME"
            | "REMOVE_EXTENSION"
            | "REPLACE_EXTENSION"
            | "NORMAL_PATH"
            | "RELATIVE_PATH"
            | "ABSOLUTE_PATH"
            | "NATIVE_PATH"
            | "CONVERT"
            | "COMPARE"
            | "HAS_ROOT_NAME"
            | "HAS_ROOT_DIRECTORY"
            | "HAS_ROOT_PATH"
            | "HAS_FILENAME"
            | "HAS_EXTENSION"
            | "HAS_STEM"
            | "HAS_RELATIVE_PART"
            | "HAS_PARENT_PATH"
            | "IS_ABSOLUTE"
            | "IS_RELATIVE"
            | "IS_PREFIX"
            | "HASH"
    )
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_cmake_path_with_mempty_args() {
        let input = "cmake_path()";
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
        assert!(diagnostics[0].message.contains("`cmake_path` expects at least `2` argument"));
    }

    #[test]
    fn test_invalid_cmake_path_with_invalid_subcommand() {
        let inputs = vec!["cmake_path((), p)", "cmake_path(A, p)"];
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
            assert!(diagnostics[0].message.contains("unexpected `cmake_path` subcommand"));
        }
    }
}
