use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    pub(crate) fn check_empty_blocks(
        &self,
        command: &CmakeCommand,
        next: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if !self.config.check_empty_blocks() {
            return;
        }

        let current_name = command.name().text().to_lowercase();
        let next_name = next.name().text().to_lowercase();
        let message = match (current_name.as_str(), next_name.as_str()) {
            ("function", "endfunction") => Some("`FUNCTION` command with empty body"),
            ("macro", "endmacro") => Some("`MACRO` command with empty body"),
            ("block", "endblock") => Some("`BLOCK` command with empty body"),
            ("foreach", "endforeach") => Some("`FOREACH` command with empty body"),
            ("while", "endwhile") => Some("`WHILE` command with empty body"),
            ("if", "endif") => Some("`IF` command with empty body"),
            _ => None,
        };

        if let Some(error_message) = message {
            let loc = command.text_range().cover(next.text_range());
            let mut diag = Diagnostic::simple(error_message, loc);
            diag.set_help(format!("`{}` block can be removed", current_name));
            diagnostics.push(diag);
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
    fn test_lint_empty_blocks() {
        let inputs: Vec<&str> = vec![
            "function()\nendfunction()",
            "macro()\nendmacro()",
            "macro()\n #[[Comment]] \n endmacro()",
            "block()\nendblock()",
            "while()\nendwhile()",
            "if()\nendif()",
        ];
        let kinds = vec!["FUNCTION", "MACRO", "MACRO", "BLOCK", "WHILE", "IF"];

        let mut config = LintConfig::new_disabled();
        config.enable_empty_blocks_check(true);

        for (index, input) in inputs.iter().enumerate() {
            let line_index = LineIndex::new(*input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let lint_diags = linter::lint(&config, &cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = format!("`{}` command with empty body", kinds[index]);
            assert_str_eq!(lint_diags[0].message(), message);
        }
    }
}
