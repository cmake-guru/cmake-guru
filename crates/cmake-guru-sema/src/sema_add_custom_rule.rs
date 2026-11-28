use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "add_custom_rule";

impl<'a> Sema<'a> {
    pub(crate) fn check_add_custom_rule_command(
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

        if argc < 2 {
            let message =
                format!("`add_custom_rule` command expects at least `2` arguments, got `{}`", argc);
            diagnostics.push(Diagnostic::simple(&message, command.text_range()));
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_add_custom_rule_command_with_unexpected_argc() {
        let inputs = vec!["add_custom_rule()", "add_custom_rule(COMMAND)"];
        let actual_argc = vec![0, 1];
        for (index, input) in inputs.iter().enumerate() {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = format!(
                "`add_custom_rule` command expects at least `2` arguments, got `{}",
                actual_argc[index]
            );
            assert!(sema_diags[0].message().contains(&message));
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_add_custom_rule_command() {
        let inputs = vec![
            "
            function(add_custom_rule a b c d)
            endfunction()
            add_custom_rule(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `add_custom_rule` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
