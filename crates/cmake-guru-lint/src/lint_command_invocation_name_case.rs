use crate::linter::Linter;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Linter<'a> {
    pub(crate) fn check_command_invocation_name_case(
        &self,
        command: &CmakeCommand,
        command_name: &String,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let case_style = self.config.command_invocation_name_case_style();
        if !case_style.is_matches_styles(command_name) {
            let loc = command.name().text_range();
            let message =
                format!("Command invocation name doesn't matches `{}` case style", case_style);
            diagnostics.push(Diagnostic::simple(message, loc));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::linter;

    use line_index::LineIndex;
    use pretty_assertions::assert_str_eq;

    use cmake_guru_config::lint_config::LintConfig;
    use cmake_guru_config::name_style::NameStyle;
    use cmake_guru_syntax::parse_cmake_text;

    #[test]
    fn test_lint_valid_commands_case_style_lower() {
        let inputs = vec!["command()", "bigcommand()", "big_command()"];

        let mut config = LintConfig::new_disabled();
        config.set_command_invocation_name_case(NameStyle::Lower);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert!(lint_diags.is_empty());
        }
    }

    #[test]
    fn test_lint_invalid_commands_case_style_lower() {
        let inputs = vec!["Command()", "commanD()", "BigCommand()", "Big_Command()"];

        let mut config = LintConfig::new_disabled();
        config.set_command_invocation_name_case(NameStyle::Lower);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "Command invocation name doesn't matches `lower_case` case style";
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }

    #[test]
    fn test_lint_valid_commands_case_style_upper() {
        let inputs = vec!["COMMAND()", "FUNCTION()", "CMAKE_POLICY()"];

        let mut config = LintConfig::new_disabled();
        config.set_command_invocation_name_case(NameStyle::Upper);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert!(lint_diags.is_empty());
        }
    }

    #[test]
    fn test_lint_invalid_commands_case_style_upper() {
        let inputs = vec!["command()", "Command()", "ComManD()", "BigCommand()", "Big_Command()"];

        let mut config = LintConfig::new_disabled();
        config.set_command_invocation_name_case(NameStyle::Upper);

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = "Command invocation name doesn't matches `upper_case` case style";
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }
}
