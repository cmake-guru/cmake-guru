use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_parse_arguments_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        // cmake_parse_arguments(prefix options single multi <ARGN>)
        //                         1       2      3      4
        // or
        // cmake_parse_arguments(PARSE_ARGV N prefix options single multi)
        //
        // or
        // cmake_parse_arguments(PARSE_ARGN prefix options single multi)
        if argc < 4 {
            let message = "must be called with at least 4 arguments.";
            diagnostics.push(Diagnostic::new(message, command.start_loc));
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
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let sema_results = sema::run_semantic_analysis(&cmake_module);
            assert!(sema_results.is_err());
            let diagnostics = sema_results.err().unwrap();
            assert_eq!(diagnostics.len(), 1);
            let message = "must be called with at least 4 arguments.";
            assert!(diagnostics[0].message.contains(message));
        }
    }
}
