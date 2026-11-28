use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "math";

impl<'a> Sema<'a> {
    pub(crate) fn check_math_command(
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
            let message = "`math` expects at least `1` argument, got `0`";
            diagnostics.push(Diagnostic::simple(message, command.text_range()));
            return;
        }

        if let Some(argument) = command.first_arg()
            && !is_valid_math_subcommand(&argument.text())
        {
            let message = format!(
                "`math` expects `[EXPR|INCREMENT|DECREMENT]` subcommand, got `{}`",
                argument.text()
            );
            diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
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
        assert_str_eq!(sema_diags[0].message(), "`math` expects at least `1` argument, got `0`");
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
            assert!(sema_diags[0].message().contains(message));
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_math_command() {
        let inputs = vec![
            "
            function(math a b c d)
            endfunction()
            math(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `math` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
