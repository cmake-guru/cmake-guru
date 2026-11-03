use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeArgument;
use cmake_guru_syntax::ast::CmakeArgumentNode;
use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_add_executable_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc == 0 {
            let message = "`add_executable` is called with incorrect number of arguments";
            diagnostics.push(Diagnostic::new(message, command.start_loc));
            return;
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            if let CmakeArgument::Argument(name, source_loc) = argument {
                if is_reserved_target_name(name) {
                    let message =
                        format!("target `{}` is reserved, please choose another name", name);
                    diagnostics.push(Diagnostic::new(&message, *source_loc));
                }
            } else {
                let message = "unexpected first argument";
                diagnostics.push(Diagnostic::new(message, command.start_loc));
            }
        }
    }
}

#[inline]
fn is_reserved_target_name(name: &str) -> bool {
    matches!(
        name,
        "all"
            | "ALL_BUILD"
            | "help"
            | "install"
            | "INSTALL"
            | "preinstall"
            | "clean"
            | "edit_cache"
            | "rebuild_cache"
            | "ZERO_CHECK"
    )
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_add_exeutable_command_with_no_args() {
        let input = "add_executable()";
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
        let expected_message = "`add_executable` is called with incorrect number of arguments";
        assert!(diagnostics[0].message.contains(&expected_message));
    }

    #[test]
    fn test_invalid_add_exeutable_command_with_reserved_target_name() {
        let inputs =
            vec!["add_executable(all)", "add_executable(ALL_BUILD)", "add_executable(install)"];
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
            let expected_message = "is reserved, please choose another name";
            assert!(diagnostics[0].message.contains(&expected_message));
        }
    }
}
