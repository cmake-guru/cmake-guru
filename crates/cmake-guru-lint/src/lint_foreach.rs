use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    pub(crate) fn check_foreach_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if self.config.use_range_identifier_in_foreach()
            && let Some(second_argument) = command.args().nth(1)
        {
            // `range` is an identifier, the keyword in Cmake is `RANGE`
            if second_argument.text() == "range" {
                let message = "`range` is normal identifier not the `RANGE` keyword`";
                let loc = second_argument.text_range();
                let help = Some("Change it to `RANGE`.".to_string());
                diagnostics.push(Diagnostic::new(message, loc, help, None));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::linter;

    use line_index::LineIndex;

    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    use cmake_guru_config::lint_config::LintConfig;
    use cmake_guru_syntax::parse_cmake_text;

    #[test]
    fn test_lint_foreach_with_range_identifier() {
        let inputs =
            vec!["foreach(i range 10)", "foreach(i range 1 10)", "foreach(i range 1 10 1)"];

        let mut config = LintConfig::new_disabled();
        config.enable_use_range_identifier_in_foreach(true);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "`range` is normal identifier not the `RANGE` keyword`";
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }
}
