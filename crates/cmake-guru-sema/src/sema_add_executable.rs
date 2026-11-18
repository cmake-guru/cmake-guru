use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_add_executable_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc == 0 {
            let message = "`add_executable` is called with incorrect number of arguments";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    let name = token.text();
                    if is_reserved_target_name(name) {
                        let message =
                            format!("target `{}` is reserved, please choose another name", name);
                        diagnostics.push(Diagnostic::new(&message, token.offset()));
                    }
                }
                Argument::ParenArg(_) => {
                    let message = "unexpected first argument";
                    diagnostics.push(Diagnostic::new(message, command.name().offset()));
                }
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
        let (cmake_script, syntax_diags) = parser::parse(&tokens);
        assert!(syntax_diags.is_empty());
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        let expected_message = "`add_executable` is called with incorrect number of arguments";
        assert!(sema_diags[0].message.contains(&expected_message));
    }

    #[test]
    fn test_invalid_add_exeutable_command_with_reserved_target_name() {
        let inputs =
            vec!["add_executable(all)", "add_executable(ALL_BUILD)", "add_executable(install)"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "is reserved, please choose another name";
            assert!(sema_diags[0].message.contains(&expected_message));
        }
    }
}
