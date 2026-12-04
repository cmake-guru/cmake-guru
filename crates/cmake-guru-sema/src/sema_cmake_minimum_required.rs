use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "cmake_minimum_required";

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_minimum_required_command(
        &mut self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        self.is_cmake_minimum_required_called = true;

        let argc = command.args_count();
        if self.check_user_defnined_command(command, COMMAND_NAME, argc, diagnostics) {
            return;
        }

        if argc < 2 {
            let message = "`cmake_minimum_required` expects at least `2` argument";
            let help_message = Some(
                "Expected `cmake_minimum_required(VERSION <min>[...<policy_max>] [FATAL_ERROR])`"
                    .to_string(),
            );
            diagnostics.push(Diagnostic::new(message, command.text_range(), help_message, None));
            return;
        }

        if let Some(argument) = command.first_arg()
            && argument.text() != "VERSION"
        {
            let message =
                format!("exepct `VERSION` as first subcommand, found `{}`", argument.text());
            diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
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
    fn test_invalid_enable_testing_arguments() {
        let inputs = vec!["cmake_minimum_required()", "cmake_minimum_required(VERSION)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "`cmake_minimum_required` expects at least `2` argument";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }

    #[test]
    fn test_invalid_minimum_required() {
        let inputs = vec![
            "cmake_minimum_required(version 1)",
            "cmake_minimum_required((VERSION) 1)",
            "cmake_minimum_required(1 1)",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "exepct `VERSION` as first subcommand";
            assert!(sema_diags[0].message().contains(message));
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_cmake_minimum_required_command() {
        let inputs = vec![
            "
            function(cmake_minimum_required a b c d)
            endfunction()
            cmake_minimum_required(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `cmake_minimum_required` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
