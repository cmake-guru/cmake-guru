use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "list";

impl<'a> Sema<'a> {
    pub(crate) fn check_list_command(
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
            let message = format!("`list` expects at least `2` arguments, got `{}`", argc);
            diagnostics.push(Diagnostic::simple(&message, command.text_range()));
            return;
        }

        if let Some(argument) = command.first_arg()
            && !is_valid_list_subcommand(&argument.text())
        {
            let message = "unexpected subcommand for `list` command";
            diagnostics.push(Diagnostic::simple(message, argument.text_range()));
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
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_list_command_with_no_args() {
        let inputs = vec!["list()"];

        let actual_argc = vec![0];
        for (index, input) in inputs.iter().enumerate() {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message =
                format!("`list` expects at least `2` arguments, got `{}`", actual_argc[index]);
            assert_str_eq!(sema_diags[0].message(), expected_message);
        }
    }

    #[test]
    fn test_invalid_list_command_with_invalid_subcommand() {
        let inputs = vec!["list((LENGTH), a, c)", "list(true, a, c)", "list(sort, a, c)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert_str_eq!(sema_diags[0].message(), "unexpected subcommand for `list` command");
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_list_command() {
        let inputs = vec![
            "
            function(list a b c d)
            endfunction()
            list(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `list` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
