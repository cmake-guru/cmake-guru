use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_add_custom_rule_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc < 2 {
            let message =
                format!("`add_custom_rule` command expects at least `2` arguments, got `{}`", argc);
            diagnostics.push(Diagnostic::new(&message, command.start_loc));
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
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let sema_results = sema::run_semantic_analysis(&cmake_module);
            assert!(sema_results.is_err());
            let diagnostics = sema_results.err().unwrap();
            assert_eq!(diagnostics.len(), 1);
            let message = format!(
                "`add_custom_rule` command expects at least `2` arguments, got `{}",
                actual_argc[index]
            );
            assert!(diagnostics[0].message.contains(&message));
        }
    }
}
