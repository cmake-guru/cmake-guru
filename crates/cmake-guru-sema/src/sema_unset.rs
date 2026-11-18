use crate::sema::Sema;

use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_unset_command(&self, command: &Command, diagnostics: &mut Vec<Diagnostic>) {
        let argc = command.arguments().count();
        if argc == 0 || argc > 2 {
            let message = "`unset` called with incorrect number of arguments";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;

    #[test]
    fn test_invalid_unset_command_args_count() {
        let inputs = vec!["unset()", "unset(a, b, c)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert!(diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "`unset` called with incorrect number of arguments";
            assert!(sema_diags[0].message.contains(message));
        }
    }
}
