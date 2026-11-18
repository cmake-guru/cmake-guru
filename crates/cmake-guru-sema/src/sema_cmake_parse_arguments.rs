use crate::sema::Sema;

use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_parse_arguments_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        // cmake_parse_arguments(prefix options single multi <ARGN>)
        //                         1       2      3      4
        // or
        // cmake_parse_arguments(PARSE_ARGV N prefix options single multi)
        //
        // or
        // cmake_parse_arguments(PARSE_ARGN prefix options single multi)
        if argc < 4 {
            let message = "must be called with at least 4 arguments.";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_math_command_args_count() {
        let inputs = vec![
            "cmake_parse_arguments()",
            "cmake_parse_arguments(A)",
            "cmake_parse_arguments(A B)",
        ];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "must be called with at least 4 arguments.";
            assert!(sema_diags[0].message.contains(message));
        }
    }
}
