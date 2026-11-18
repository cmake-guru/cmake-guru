use crate::sema::Sema;

use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_add_custom_rule_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc < 2 {
            let message =
                format!("`add_custom_rule` command expects at least `2` arguments, got `{}`", argc);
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
    fn test_invalid_add_custom_rule_command_with_no_args() {
        let inputs = vec!["add_custom_rule()", "add_custom_rule(COMMAND)"];
        let actual_argc = vec![0, 1];
        for (index, input) in inputs.iter().enumerate() {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = format!(
                "`add_custom_rule` command expects at least `2` arguments, got `{}",
                actual_argc[index]
            );
            assert!(sema_diags[0].message.contains(&message));
        }
    }
}
