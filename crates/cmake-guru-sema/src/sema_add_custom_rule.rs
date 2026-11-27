use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Sema<'a> {
    pub(crate) fn check_add_custom_rule_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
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
}
