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
            assert_str_eq!(sema_diags[0].message, expected_message);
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
            assert_str_eq!(sema_diags[0].message, "unexpected subcommand for `list` command");
        }
    }
}
