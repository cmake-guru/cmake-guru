use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_kind::SyntaxKind;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    pub fn check_final_newline(&self, diagnostics: &mut Vec<Diagnostic>) {
        if !self.config.check_missing_final_newline() {
            return;
        }

        if let Some(last_token) = self.script.syntax().last_token()
            && last_token.kind() != SyntaxKind::NEW_LINE
        {
            let message = "No newline at end of file";
            diagnostics.push(Diagnostic::simple(message, last_token.text_range()));
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::linter;

    use cmake_guru_syntax::parse_cmake_text;
    use line_index::LineIndex;
    use pretty_assertions::assert_str_eq;

    use cmake_guru_config::lint_config::LintConfig;

    #[test]
    fn test_lint_missing_final_newline() {
        let inputs = vec!["command()", "command() ", "command()\n "];
        let mut config = LintConfig::new_disabled();
        config.enable_missing_final_newline_check(true);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "No newline at end of file";
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }
}
