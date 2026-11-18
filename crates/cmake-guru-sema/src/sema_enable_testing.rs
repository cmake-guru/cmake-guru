use crate::sema::Sema;

use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_enable_testing_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc != 0 {
            let diag =
                Diagnostic::new("`enable_testing` requires 0 arguments", command.name().offset());
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;

    #[test]
    fn test_invalid_enable_testing_arguments() {
        let input = "enable_testing(true)";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert!(diags.is_empty());
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert!(sema_diags[0].message.contains("`enable_testing` requires 0 arguments"));
    }
}
