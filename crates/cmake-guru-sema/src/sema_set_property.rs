use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "set_property";

impl<'a> Sema<'a> {
    pub(crate) fn check_set_property_command(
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
            let message = format!("`set_property` expects at least `2` arguments, got `{}`", argc);
            diagnostics.push(Diagnostic::simple(&message, command.text_range()));
            return;
        }

        if let Some(argument) = command.first_arg()
            && !is_valid_set_property_subcommand(&argument.text())
        {
            let message = format!("invalid scope `{}`", argument.text());
            diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
        }
    }
}

#[inline]
fn is_valid_set_property_subcommand(subcommand: &str) -> bool {
    matches!(
        subcommand,
        "GLOBAL"
            | "DIRECTORY"
            | "RULE"
            | "TARGET"
            | "FILE_SET"
            | "SOURCE"
            | "TEST"
            | "CACHE"
            | "INSTALL"
    )
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_set_property_with_no_args() {
        let inputs = vec!["set_property()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "`set_property` expects at least `2` arguments, got `0`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_first_scope() {
        let inputs =
            vec!["set_property(A, B)", "set_property(B, B)", "set_property((GLOBAL), (GLOBAL))"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("invalid scope"));
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_set_property_command() {
        let inputs = vec![
            "
            function(set_property a b c d)
            endfunction()
            set_property(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `set_property` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
