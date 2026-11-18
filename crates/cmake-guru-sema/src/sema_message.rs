use crate::sema::Sema;

use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_message_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc == 0 {
            let message = format!("`message` requires at least 1 argument, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.name().offset()));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_message_command_with_no_args() {
        let input = "message()";
        let tokens_result = lexer::tokenize(input);
        assert!(tokens_result.is_ok());
        let tokens = tokens_result.unwrap();
        let (cmake_script, syntax_diags) = parser::parse(&tokens);
        assert!(syntax_diags.is_empty());
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert!(sema_diags[0].message.contains("`message` requires at least 1 argument"));
    }
}
