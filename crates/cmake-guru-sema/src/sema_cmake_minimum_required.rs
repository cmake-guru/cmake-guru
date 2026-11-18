use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_minimum_required_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc < 2 {
            let message = "`cmake_minimum_required` expects at least `2` argument";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    if token.text() != "VERSION" {
                        let message = format!(
                            "exepct `VERSION` as first subcommand, found `{}`",
                            token.text()
                        );
                        diagnostics.push(Diagnostic::new(&message, token.offset()));
                    }
                }
                Argument::ParenArg(_) => {
                    let message = "exepct `VERSION` as first subcommand";
                    diagnostics.push(Diagnostic::new(message, command.name().offset()));
                }
            }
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
            assert_str_eq!(sema_diags[0].message, message);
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
            assert!(sema_diags[0].message.contains(message));
        }
    }
}
