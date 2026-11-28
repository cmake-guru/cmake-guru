use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "set";

impl<'a> Sema<'a> {
    pub(crate) fn check_set_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if self.check_user_defnined_command(command, COMMAND_NAME, argc, diagnostics) {
            return;
        }

        if argc == 0 {
            let message = "`set` called with incorrect number of arguments";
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
    fn test_invalid_set_command_args_count() {
        let inputs = vec!["set()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "`set` called with incorrect number of arguments";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_set_command() {
        let inputs = vec![
            "
            function(set a b c d)
            endfunction()
            set(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `set` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
