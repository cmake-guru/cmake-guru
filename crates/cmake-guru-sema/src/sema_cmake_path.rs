use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_path_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc < 2 {
            let message = "`cmake_path` expects at least `2` argument";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    if !is_valid_cmake_path_subcommand(token.text()) {
                        let message =
                            format!("unexpected `cmake_path` subcommand `{}`", token.text());
                        diagnostics.push(Diagnostic::new(&message, token.offset()));
                    }
                }
                Argument::ParenArg(_) => {
                    let message = "unexpected `cmake_path` subcommand";
                    diagnostics.push(Diagnostic::new(message, command.name().offset()));
                }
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
        let (cmake_script, syntax_diags) = parser::parse(&tokens);
        assert!(syntax_diags.is_empty());
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert!(sema_diags[0].message.contains("`cmake_path` expects at least `2` argument"));
    }

    #[test]
    fn test_invalid_cmake_path_with_invalid_subcommand() {
        let inputs = vec!["cmake_path((), p)", "cmake_path(A, p)"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("unexpected `cmake_path` subcommand"));
        }
    }
}
