use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "cmake_parse_arguments";

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_parse_arguments_command(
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

        // cmake_parse_arguments(prefix options single multi <ARGN>)
        //                         1       2      3      4
        // or
        // cmake_parse_arguments(PARSE_ARGV N prefix options single multi)
        //
        // or
        // cmake_parse_arguments(PARSE_ARGN prefix options single multi)
        if argc < 4 {
            let message = "must be called with at least 4 arguments.";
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
    fn test_invalid_math_command_args_count() {
        let inputs = vec![
            "cmake_parse_arguments()",
            "cmake_parse_arguments(A)",
            "cmake_parse_arguments(A B)",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert_str_eq!(sema_diags[0].message(), "must be called with at least 4 arguments.");
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_cmake_parse_arguments_command() {
        let inputs = vec![
            "
            function(cmake_parse_arguments a b c d)
            endfunction()
            cmake_parse_arguments(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `cmake_parse_arguments` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
