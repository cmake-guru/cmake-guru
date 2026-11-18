use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_math_command(&self, command: &Command, diagnostics: &mut Vec<Diagnostic>) {
        let argc = command.arguments().count();
        if argc == 0 {
            let message = "`math` expects at least `1` argument, got `0`";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    if !is_valid_math_subcommand(token.text()) {
                        let message = format!(
                            "`math` expects `[EXPR|INCREMENT|DECREMENT]` subcommand, got `{}`",
                            token.text()
                        );
                        diagnostics.push(Diagnostic::new(&message, token.offset()));
                    }
                }
                Argument::ParenArg(_) => {
                    let message = "`math` expects `[EXPR|INCREMENT|DECREMENT]` subcommand";
                    diagnostics.push(Diagnostic::new(message, command.name().offset()));
                }
            }
        }
    }
}

#[inline]
fn is_valid_math_subcommand(subcommand: &str) -> bool {
    matches!(subcommand, "EXPR" | "INCREMENT" | "DECREMENT")
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_math_command_with_no_args() {
        let input = "math()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message, "`math` expects at least `1` argument, got `0`");
    }

    #[test]
    fn test_string_invalid_subcommands() {
        let inputs = vec!["math((EXPR))", "math(PLUS)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "`math` expects `[EXPR|INCREMENT|DECREMENT]` subcommand";
            assert!(sema_diags[0].message.contains(message));
        }
    }
}
