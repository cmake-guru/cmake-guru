use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;
use cmake_guru_syntax::text_range::TextRange;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    pub(crate) fn check_commands_on_same_line(
        &self,
        command: &CmakeCommand,
        next: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if !self.config.check_multi_commands_on_same_line() {
            return;
        }

        let start_line_col = self.line_index.line_col(command.text_range().start());
        let end_line_col = self.line_index.line_col(next.text_range().end());
        if start_line_col.line == end_line_col.line {
            let loc = TextRange::new(command.text_range().start(), next.text_range().end());
            let message = "Multiple commands on a single line";
            diagnostics.push(Diagnostic::simple(message, loc));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lint_config::LintConfig;
    use crate::linter;
    use cmake_guru_syntax::parse_cmake_text;
    use line_index::LineIndex;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_lint_commands_on_same_line() {
        let inputs = vec![
            "command_one() command_two()",
            "command_one() #[[Comment]] command_two()",
            "command_one() #[==[Comment]==] command_two()",
        ];

        let mut config = LintConfig::new_disabled();
        config.enable_multi_commands_on_same_line_check(true);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "Multiple commands on a single line";
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }
}
