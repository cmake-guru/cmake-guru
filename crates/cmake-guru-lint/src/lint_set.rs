use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    #[inline]
    pub(crate) fn check_set_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if !self.config.check_use_set_to_unset_variable() {
            return;
        }

        let argc = command.args_count();
        if argc == 1 {
            let message = "use `unset` to reset variable";
            let loc = command.text_range();
            let help =
                Some(format!("Change it to `unset({})`.", command.first_arg().unwrap().text()));
            diagnostics.push(Diagnostic::new(message, loc, help, None));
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
    fn test_lint_set_with_one_variable() {
        let inputs = vec!["set(a)", "set(${A})"];

        let mut config = LintConfig::new_disabled();
        config.enable_use_set_to_unset_variable_check(true);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            assert_str_eq!(lint_diags[0].message(), "use `unset` to reset variable");
        }
    }
}
