use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "export";

impl<'a> Sema<'a> {
    pub(crate) fn check_export_command(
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
            return;
        }

        if let Some(argument) = command.first_arg()
            && !is_export_subcommand(&argument.text())
        {
            let message = format!("unexpected `export` subcommand `{}`", argument.text());
            diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
        }
    }
}

#[inline]
fn is_export_subcommand(subcommand: &str) -> bool {
    matches!(subcommand, "TARGETS" | "EXPORT" | "SETUP" | "PACKAGE" | "PACKAGE_INFO" | "SBOM")
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_valid_export_commands_with_no_args() {
        let input = "export()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 0);
    }

    #[test]
    fn test_invalid_file_invalid_subcommand() {
        let inputs = vec!["export(())", "export(targets)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("unexpected `export` subcommand"));
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_export_command() {
        let inputs = vec![
            "
            function(export a b c d)
            endfunction()
            export(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `export` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
