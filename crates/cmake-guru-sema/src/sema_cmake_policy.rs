use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_policy_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc == 0 {
            let message = "`cmake_poilicy` expects at least `1` argument";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    let subcommand = token.text();
                    if !is_valid_cmake_policy_mode(subcommand) {
                        let message = format!("unexpected first argument `{}`", subcommand);
                        diagnostics.push(Diagnostic::new(&message, token.offset()));
                    }

                    if matches!(subcommand, "PUSH" | "POP") && argc > 1 {
                        let message = format!(
                            "cmake_poilicy({}) expect no addtional arguments other than the {}",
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
fn is_valid_cmake_policy_mode(mode: &str) -> bool {
    matches!(mode, "SET" | "GET" | "PUSH" | "POP" | "VERSION" | "GET_WARNING" | "ISSUE_WARNING")
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_cmake_policy_with_mempty_args() {
        let input = "cmake_policy()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message, "`cmake_poilicy` expects at least `1` argument");
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_first_argument() {
        let inputs = vec!["cmake_policy(A)", "cmake_policy(B)", "cmake_policy((POP))"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("unexpected first argument"));
        }
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_extra_arguments_after_push_pop() {
        let inputs = vec!["cmake_policy(PUSH 1)", "cmake_policy(POP 1)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("expect no addtional arguments other than the"));
        }
    }
}
