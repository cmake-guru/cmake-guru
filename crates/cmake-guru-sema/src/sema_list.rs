use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_list_command(&self, command: &Command, diagnostics: &mut Vec<Diagnostic>) {
        let argc = command.arguments().count();
        if argc < 2 {
            let message = format!("`list` expects at least `2` arguments, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    if !is_valid_list_subcommand(token.text()) {
                        let message = "unexpected subcommand for `list` command";
                        diagnostics.push(Diagnostic::new(message, token.offset()));
                    }
                }
                Argument::ParenArg(_) => {
                    let message = "unexpected subcommand for `list` command";
                    diagnostics.push(Diagnostic::new(message, command.name().offset()));
                }
            }
        }
    }
}

#[inline]
fn is_valid_list_subcommand(subcommand: &str) -> bool {
    matches!(
        subcommand,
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
    )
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
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message =
                format!("`list` expects at least `2` arguments, got `{}`", actual_argc[index]);
            assert!(sema_diags[0].message.contains(&expected_message));
        }
    }

    #[test]
    fn test_invalid_list_command_with_invalid_subcommand() {
        let inputs = vec!["list((LENGTH), a, c)", "list(true, a, c)", "list(sort, a, c)"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("unexpected subcommand for `list` command"));
        }
    }
}
