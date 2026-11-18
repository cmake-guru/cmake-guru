use crate::sema::Sema;

use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_option_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if !(2..=3).contains(&argc) {
            let message = "`option` called with incorrect number of arguments";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_option_command_args_count() {
        let inputs = vec!["option()", "option(a, b, c, d)"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "`option` called with incorrect number of arguments";
            assert!(sema_diags[0].message.contains(message));
        }
    }
}
