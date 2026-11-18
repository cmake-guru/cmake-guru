use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::text_range::TextRange;

use crate::linter::Linter;

impl<'a> Linter<'a> {
    pub(crate) fn check_empty_blocks(
        &self,
        command: &Command,
        next: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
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
            let loc = TextRange::new(command.start_loc(), next.end_loc());
            diagnostics.push(Diagnostic::new(error_message, loc));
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
        for (index, input) in inputs.iter().enumerate() {
            let line_index = LineIndex::new(*input);
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let lint_diags = linter::lint(&cmake_script, &line_index);
            assert_eq!(lint_diags.len(), 1);
            let message = format!("`{}` command with empty body", kinds[index]);
            assert!(lint_diags[0].message.eq(&message));
        }
    }
}
