use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    pub(crate) fn check_optional_condition_in_control_flow(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if !self.config.check_use_optional_argument_in_control_flow() {
            return;
        }

        if command.first_arg().is_some() {
            let message = "The optional argument is supported for backward compatibility only.";
            let help = Some(format!("Change it to `{}()`.", command.name_str()));
            diagnostics.push(Diagnostic::new(message, command.text_range(), help, None));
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
    fn test_lint_control_flow_optional_conditions() {
        let inputs = vec![
            "endfunction(foo)",
            "endmacro(foo)",
            "endforeach(TRUE)",
            "endif(FALSE)",
            "endwhile(FALSE)",
        ];

        let mut config = LintConfig::new_disabled();
        config.enable_use_optional_argument_in_control_flow_check(true);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "The optional argument is supported for backward compatibility only.";
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }
}
