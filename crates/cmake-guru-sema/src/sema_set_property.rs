use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_set_property_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc < 2 {
            let message = format!("`set_property` expects at least `2` arguments, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    if !is_valid_set_property_subcommand(token.text()) {
                        let message = format!("invalid scope `{}`", token.text());
                        diagnostics.push(Diagnostic::new(&message, command.name().offset()));
                    }
                }
                Argument::ParenArg(_) => {
                    let message = "invalid scope";
                    diagnostics.push(Diagnostic::new(message, command.name().offset()));
                }
            }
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
            assert_str_eq!(sema_diags[0].message, message);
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
            assert!(sema_diags[0].message.contains("invalid scope"));
        }
    }
}
