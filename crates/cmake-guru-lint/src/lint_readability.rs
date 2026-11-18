use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::text_range::TextRange;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    pub(crate) fn check_commands_on_same_line(
        &self,
        command: &Command,
        next: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let start_line_col = self.line_index.line_col(command.start_loc().into());
        let end_line_col = self.line_index.line_col(next.start_loc().into());
        if start_line_col.line == end_line_col.line {
            let loc = TextRange::new(command.start_loc(), next.end_loc());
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
    use line_index::LineIndex;

    #[test]
    fn test_lint_commands_on_same_line() {
        let inputs = vec![
            "command_one() command_two()",
            "command_one() #[[Comment]] command_two()",
            "command_one() #[==[Comment]==] command_two()",
        ];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let lint_diags = linter::lint(&cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "Multiple commands on a single line";
            assert!(lint_diags[0].message.eq(message));
        }
    }
}
