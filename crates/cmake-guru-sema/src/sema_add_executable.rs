use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "add_executable";

impl<'a> Sema<'a> {
    pub(crate) fn check_add_executable_command(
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

        if argc == 0 {
            let message = "`add_executable` is called with incorrect number of arguments";
            diagnostics.push(Diagnostic::simple(message, command.text_range()));
            return;
        }

        if let Some(argument) = command.first_arg() {
            if argument.is_paren_arg() {
                let message = "unexpected first argument";
                diagnostics.push(Diagnostic::simple(message, argument.text_range()));
                return;
            }

            if let Some(name) = argument.name_str()
                && is_reserved_target_name(&name)
            {
                let message = format!("target `{}` is reserved, please choose another name", name);
                diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
            }
        }
    }
}

#[inline]
fn is_reserved_target_name(name: &str) -> bool {
    matches!(
        name,
        "all"
            | "ALL_BUILD"
            | "help"
            | "install"
            | "INSTALL"
            | "preinstall"
            | "clean"
            | "edit_cache"
            | "rebuild_cache"
            | "ZERO_CHECK"
    )
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_add_exeutable_command_with_no_args() {
        let input = "add_executable()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        let expected_message = "`add_executable` is called with incorrect number of arguments";
        assert_str_eq!(sema_diags[0].message(), expected_message);
    }

    #[test]
    fn test_invalid_add_exeutable_command_with_reserved_target_name() {
        let inputs =
            vec!["add_executable(all)", "add_executable(ALL_BUILD)", "add_executable(install)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "is reserved, please choose another name";
            assert!(sema_diags[0].message().contains(&expected_message));
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_add_executable_command() {
        let inputs = vec![
            "
            function(add_executable a b c d)
            endfunction()
            add_executable(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `add_executable` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
