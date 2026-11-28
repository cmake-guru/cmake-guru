use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "cmake_diagnostic";

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_diagnostic_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if let Some(signature) = self.scope_context.get_signature(COMMAND_NAME) {
            if signature.params_count() > argc {
                let message = format!(
                    "{} `{}` expects `{}` argument, called with `{}`",
                    signature.kind(),
                    COMMAND_NAME,
                    signature.params_count(),
                    argc
                );
                let loc = command.text_range();
                diagnostics.push(Diagnostic::simple(message, loc));
            }
            return;
        }

        if argc == 0 {
            let message =
                format!("`cmake_diagnostic` expects at least `1` argument, got `{}`", argc);
            diagnostics.push(Diagnostic::simple(&message, command.text_range()));
            return;
        }

        if let Some(argument) = command.first_arg() {
            if argument.is_paren_arg() {
                let message = "unexpected first argument";
                diagnostics.push(Diagnostic::simple(message, argument.text_range()));
                return;
            }

            if let Some(subcommand) = argument.name_str() {
                if !is_valid_diagnostic_mode(&subcommand) {
                    let message = format!("unexpected first argument `{}`", subcommand);
                    diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
                }

                if matches!(subcommand.as_str(), "PUSH" | "POP") && argc > 1 {
                    let message = format!(
                        "cmake_diagnostic({}) expect no addtional arguments other than the {}",
                        subcommand, subcommand
                    );
                    diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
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
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_cmake_diagnostic_commands_with_no_args() {
        let inputs = vec!["cmake_diagnostic()"];
        let actual_argc = vec![0];
        for (index, input) in inputs.iter().enumerate() {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = format!(
                "`cmake_diagnostic` expects at least `1` argument, got `{}`",
                actual_argc[index]
            );
            assert_str_eq!(sema_diags[0].message(), expected_message);
        }
    }

    #[test]
    fn test_invalid_cmake_diagnostic_invalid_first_argument() {
        let inputs = vec!["cmake_diagnostic(A)", "cmake_diagnostic(B)", "cmake_diagnostic((POP))"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("unexpected first argument"));
        }
    }

    #[test]
    fn test_invalid_cmake_diagnostic_invalid_extra_arguments_after_push_pop() {
        let inputs = vec!["cmake_diagnostic(PUSH 1)", "cmake_diagnostic(POP 1)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(
                sema_diags[0].message().contains("expect no addtional arguments other than the")
            );
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_cmake_diagnostic_command() {
        let inputs = vec![
            "
            function(cmake_diagnostic a b c d)
            endfunction()
            cmake_diagnostic(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `cmake_diagnostic` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
