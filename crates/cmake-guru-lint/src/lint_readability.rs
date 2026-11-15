use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    pub(crate) fn check_commands_on_same_line(
        &self,
        command: &Command,
        next: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let first_line = command.start_loc().start().line();
        let next_line = next.end_loc().start().line();
        if first_line == next_line {
            let loc = command.start_loc().cover(next.end_loc());
            let message = "Multiple commands on a single line";
            diagnostics.push(Diagnostic::new(message, loc));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::linter;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_lint_commands_on_same_line() {
        let inputs = vec![
            "command_one() command_two()",
            "command_one() #[[Comment]] command_two()",
            "command_one() #[==[Comment]==] command_two()",
        ];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let lint_diags = linter::lint(&cmake_script);
            assert_eq!(lint_diags.len(), 1);
            let message = "Multiple commands on a single line";
            assert!(lint_diags[0].message.eq(message));
        }
    }
}
