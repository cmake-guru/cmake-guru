use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "project";

impl<'a> Sema<'a> {
    pub(crate) fn check_project_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if self.check_user_defnined_command(command, COMMAND_NAME, argc, diagnostics) {
            return;
        }

        if argc == 0 {
            let message = "project name is required as the first argument";
            let help = Some("Expected `project(<PROJECT-NAME> ...)`".to_string());
            diagnostics.push(Diagnostic::new(message, command.text_range(), help, None));
        }

        if !self.is_cmake_minimum_required_called {
            let message =
                "cmake_minimum_required() should be called prior to this top-level project()";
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
    fn test_invalid_project_command_with_no_args() {
        let input = "
            cmake_minimum_required(VERSION 3.10.0)
            project()
        ";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message(), "project name is required as the first argument");
    }

    #[test]
    fn test_invalid_call_to_overrided_project_command() {
        let inputs = vec![
            "
            function(project a b c d)
            endfunction()
            project(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `project` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }

    #[test]
    fn test_calling_project_before_cmake_minimum_required() {
        let inputs = vec![
            "
            project(project VERSION 0.1.0)
            ",
            "
            project(project VERSION 0.1.0)
            cmake_minimum_required(VERSION 3.10.0)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message =
                "cmake_minimum_required() should be called prior to this top-level project()";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
