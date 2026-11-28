use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Sema<'a> {
    pub(crate) fn check_command_invocation(
        &self,
        command: &CmakeCommand,
        command_name: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        self.check_user_defnined_command(command, command_name, argc, diagnostics);
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::{assert_eq, assert_str_eq};

    #[test]
    fn test_command_invoke_with_correct_arguments() {
        let inputs = vec![
            "function(foo a)\nendfunction()\nfoo(1)",
            "function(foo a)\nendfunction()\nfoo(1 2)",
        ];

        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 0);
        }
    }

    #[test]
    fn test_function_invoke_with_less_arguments() {
        let inputs = vec!["function(foo a b)\nendfunction()\nfoo(1)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `foo` expects `2` argument, called with `1`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }

    #[test]
    fn test_macro_invoke_with_less_arguments() {
        let inputs = vec!["macro(foo a b)\nendmacro()\nfoo(1)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Macro `foo` expects `2` argument, called with `1`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
