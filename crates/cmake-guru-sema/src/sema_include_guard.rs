use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "include_guard";

impl<'a> Sema<'a> {
    pub(crate) fn check_include_guard_command(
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

        if argc > 1 {
            let message = format!("`include_guard` expects `1` argument, got `{}`", argc);
            diagnostics.push(Diagnostic::simple(&message, command.text_range()));
            return;
        }

        // If no arg is passed, scope is `VARIABLE` by default
        if argc == 0 {
            return;
        }

        if let Some(argument) = command.first_arg()
            && let Some(name) = argument.name_str()
            && !matches!(name.as_str(), "DIRECTORY" | "GLOBAL")
        {
            let message = "`include_guard` expects `DIRECTORY` or `GLOBAL` scope";
            diagnostics.push(Diagnostic::simple(message, command.text_range()));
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
    fn test_invalid_include_guard_commands() {
        let inputs = vec![
            "include_guard(GLOBAL, GLOBAL)",
            "include_guard(GLOBAL, GLOBAL, GLOBAL)",
            "include_guard(GLOBAL, GLOBAL, GLOBAL, GLOBAL)",
        ];

        let actual_argc = vec![2, 3, 4];
        for (index, input) in inputs.iter().enumerate() {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message =
                format!("`include_guard` expects `1` argument, got `{}`", actual_argc[index]);
            assert_str_eq!(sema_diags[0].message(), expected_message);
        }
    }

    #[test]
    fn test_invalid_include_guard_subcommands() {
        let inputs = vec!["include_guard(NON_GLOBAL)", "include_guard(NON_DIRECTORY)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "`include_guard` expects `DIRECTORY` or `GLOBAL` scope";
            assert_str_eq!(sema_diags[0].message(), expected_message);
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_include_guard_command() {
        let inputs = vec![
            "
            function(include_guard a b c d)
            endfunction()
            include_guard(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `include_guard` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
