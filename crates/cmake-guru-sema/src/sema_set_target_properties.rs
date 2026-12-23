use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "set_target_properties";

impl<'a> Sema<'a> {
    pub(crate) fn check_set_target_properties_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if self.check_user_defnined_command(command, COMMAND_NAME, argc, diagnostics) {
            return;
        }

        if argc < 2 {
            let message =
                format!("`set_target_properties` expects one or two arguments, got `{}`", argc);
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
    fn test_invalid_set_target_properties_args_count() {
        let inputs = vec!["set_target_properties()", "set_target_properties(1)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "`set_target_properties` expects one or two arguments";
            assert!(sema_diags[0].message().contains(message));
        }
    }
}
