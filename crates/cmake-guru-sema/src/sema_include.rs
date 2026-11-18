use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_include_guard_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc > 1 {
            let message = format!("`include_guard` expects `1` argument, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            return;
        }

        // If no arg is passed, scope is `VARIABLE` by default
        if argc == 0 {
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    if !matches!(token.text(), "DIRECTORY" | "GLOBAL") {
                        let message = "`include_guard` expects `DIRECTORY` or `GLOBAL` scope";
                        diagnostics.push(Diagnostic::new(message, command.name().offset()));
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

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_include_guard_commands() {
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
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message =
                format!("`include_guard` expects `1` argument, got `{}`", actual_argc[index]);
            assert!(sema_diags[0].message.contains(&expected_message));
        }
    }

    #[test]
    fn test_invalid_include_guard_subcommands() {
        let inputs = vec!["include_guard(NON_GLOBAL)", "include_guard(NON_DIRECTORY)"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "`include_guard` expects `DIRECTORY` or `GLOBAL` scope";
            assert!(sema_diags[0].message.contains(&expected_message));
        }
    }
}
