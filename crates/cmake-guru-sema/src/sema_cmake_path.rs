use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "cmake_path";

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_path_command(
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
            let message = "`cmake_path` expects at least `2` argument";
            diagnostics.push(Diagnostic::simple(message, command.text_range()));
            return;
        }

        if let Some(argument) = command.first_arg()
            && !is_valid_cmake_path_subcommand(&argument.text())
        {
            let message = format!("unexpected `cmake_path` subcommand `{}`", argument.text());
            diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
        }
    }
}

#[inline]
fn is_valid_cmake_path_subcommand(subcommand: &str) -> bool {
    matches!(
        subcommand,
        "GET"
            | "SET"
            | "APPEND"
            | "APPEND_STRING"
            | "REMOVE_FILENAME"
            | "REPLACE_FILENAME"
            | "REMOVE_EXTENSION"
            | "REPLACE_EXTENSION"
            | "NORMAL_PATH"
            | "RELATIVE_PATH"
            | "ABSOLUTE_PATH"
            | "NATIVE_PATH"
            | "CONVERT"
            | "COMPARE"
            | "HAS_ROOT_NAME"
            | "HAS_ROOT_DIRECTORY"
            | "HAS_ROOT_PATH"
            | "HAS_FILENAME"
            | "HAS_EXTENSION"
            | "HAS_STEM"
            | "HAS_RELATIVE_PART"
            | "HAS_PARENT_PATH"
            | "IS_ABSOLUTE"
            | "IS_RELATIVE"
            | "IS_PREFIX"
            | "HASH"
    )
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_cmake_path_with_mempty_args() {
        let input = "cmake_path()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message(), "`cmake_path` expects at least `2` argument");
    }

    #[test]
    fn test_invalid_cmake_path_with_invalid_subcommand() {
        let inputs = vec!["cmake_path((), p)", "cmake_path(A, p)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("unexpected `cmake_path` subcommand"));
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_cmake_path_command() {
        let inputs = vec![
            "
            function(cmake_path a b c d)
            endfunction()
            cmake_path(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `cmake_path` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
