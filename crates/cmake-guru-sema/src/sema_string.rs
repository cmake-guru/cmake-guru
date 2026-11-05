use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeArgument;
use cmake_guru_syntax::ast::CmakeArgumentNode;
use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_string_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc == 0 {
            let message = "`string` expects at least `1` argument, got `0`";
            diagnostics.push(Diagnostic::new(message, command.start_loc));
            return;
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            if let CmakeArgument::Argument(subcommand, source_loc) = argument {
                if !is_valid_string_subcommand(subcommand) {
                    let message = format!("unexpected `string` subcommand `{}`", subcommand);
                    diagnostics.push(Diagnostic::new(&message, *source_loc));
                }
            } else {
                let message = "unexpected `string` subcommand";
                diagnostics.push(Diagnostic::new(message, command.start_loc));
            }
        }
    }
}

#[inline]
fn is_valid_string_subcommand(subcommand: &str) -> bool {
    matches!(
        subcommand,
        "REGEX"
            | "REPLACE"
            | "MD5"
            | "SHA1"
            | "SHA224"
            | "SHA256"
            | "SHA384"
            | "SHA512"
            | "SHA3_224"
            | "SHA3_256"
            | "SHA3_384"
            | "SHA3_512"
            | "TOLOWER"
            | "TOUPPER"
            | "COMPARE"
            | "ASCII"
            | "HEX"
            | "CONFIGURE"
            | "LENGTH"
            | "APPEND"
            | "PREPEND"
            | "CONCAT"
            | "JOIN"
            | "SUBSTRING"
            | "STRIP"
            | "REPEAT"
            | "RANDOM"
            | "FIND"
            | "TIMESTAMP"
            | "MAKE_C_IDENTIFIER"
            | "GENEX_STRIP"
            | "UUID"
            | "JSON"
    )
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_empty_string_commands() {
        let input = "string()";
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
        assert!(diagnostics[0].message.contains("`string` expects at least `1` argument, got `0`"));
    }

    #[test]
    fn test_invalid_string_invalid_subcommands() {
        let inputs = vec!["string(())", "string((REGEX))", "string(output)"];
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
            assert!(diagnostics[0].message.contains("unexpected `string` subcommand"));
        }
    }
}
