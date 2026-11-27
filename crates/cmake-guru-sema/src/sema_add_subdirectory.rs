use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Sema<'a> {
    pub(crate) fn check_add_subdirectoty(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if argc == 0 {
            let diag =
                Diagnostic::simple("called with incorrect number of arguments", command.text_range());
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::{assert_eq, assert_str_eq};

    #[test]
    fn test_invalid_add_subdirectory_command_with_unexpected_argc() {
        let input = "add_subdirectory()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message(), "called with incorrect number of arguments");
    }
}
