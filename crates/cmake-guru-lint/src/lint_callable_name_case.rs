use crate::linter::Linter;

use cmake_guru_config::name_style::NameStyle;
use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Linter<'a> {
    pub(crate) fn check_callable_name_case(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let case_style = self.config.callable_name_case_style();
        if case_style == NameStyle::Ignore {
            return;
        }

        if let Some(callable_name) = command.first_arg()
            && !case_style.is_matches_styles(&callable_name.text())
        {
            let loc = callable_name.text_range();
            let message = format!("Callable name doesn't matches `{}` case style", case_style);
            diagnostics.push(Diagnostic::simple(message, loc));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::linter;
    use cmake_guru_config::lint_config::LintConfig;
    use cmake_guru_config::name_style::NameStyle;

    use line_index::LineIndex;
    use pretty_assertions::assert_str_eq;

    use cmake_guru_syntax::parse_cmake_text;

    #[test]
    fn test_lint_valid_callable_name_case_style_lower() {
        let inputs = vec!["function(foo)", "function(foo_bar)"];

        let mut config = LintConfig::new_disabled();
        config.set_callable_name_case(NameStyle::Lower);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert!(lint_diags.is_empty());
        }
    }

    #[test]
    fn test_lint_invalid_callable_name_case_style_lower() {
        let inputs = vec!["function(FOO)", "function(A_B)"];

        let mut config = LintConfig::new_disabled();
        config.set_callable_name_case(NameStyle::Lower);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "Callable name doesn't matches `lower_case` case style";
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }

    #[test]
    fn test_lint_valid_callable_name_case_style_upper() {
        let inputs = vec!["function(A)", "function(A_B)"];

        let mut config = LintConfig::new_disabled();
        config.set_callable_name_case(NameStyle::Upper);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert!(lint_diags.is_empty());
        }
    }

    #[test]
    fn set_callable_name_case() {
        let inputs = vec!["function(Ab)", "function(a_b)", "function(a)"];

        let mut config = LintConfig::new_disabled();
        config.set_callable_name_case(NameStyle::Upper);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "Callable name doesn't matches `upper_case` case style";
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }
}
