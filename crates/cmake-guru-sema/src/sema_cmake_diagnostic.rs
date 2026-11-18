use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_diagnostic_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc == 0 {
            let message =
                format!("`cmake_diagnostic` expects at least `1` argument, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    let subcommand = token.text();
                    if !is_valid_diagnostic_mode(subcommand) {
                        let message = format!("unexpected first argument `{}`", subcommand);
                        diagnostics.push(Diagnostic::new(&message, token.offset()));
                    }

                    if matches!(subcommand, "PUSH" | "POP") && argc > 1 {
                        let message = format!(
                            "cmake_diagnostic({}) expect no addtional arguments other than the {}",
                            subcommand, subcommand
                        );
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
fn is_valid_diagnostic_mode(mode: &str) -> bool {
    matches!(mode, "SET" | "GET" | "PUSH" | "POP" | "PROMOTE" | "DEMOTE")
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
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = format!(
                "`cmake_diagnostic` expects at least `1` argument, got `{}`",
                actual_argc[index]
            );
            assert!(sema_diags[0].message.contains(&expected_message));
        }
    }

    #[test]
    fn test_invalid_cmake_diagnostic_invalid_first_argument() {
        let inputs = vec!["cmake_diagnostic(A)", "cmake_diagnostic(B)", "cmake_diagnostic((POP))"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("unexpected first argument"));
        }
    }

    #[test]
    fn test_invalid_cmake_diagnostic_invalid_extra_arguments_after_push_pop() {
        let inputs = vec!["cmake_diagnostic(PUSH 1)", "cmake_diagnostic(POP 1)"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("expect no addtional arguments other than the"));
        }
    }
}
