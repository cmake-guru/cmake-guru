use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Sema<'a> {
    pub(crate) fn check_enable_testing_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if argc != 0 {
            let diag =
                Diagnostic::simple("`enable_testing` requires 0 arguments", command.text_range());
            diagnostics.push(diag);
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
        let input = "enable_testing(true)";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message(), "`enable_testing` requires 0 arguments");
    }
}
