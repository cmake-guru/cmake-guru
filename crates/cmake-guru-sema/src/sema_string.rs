use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_string_command(
        &self,
        command: &Command,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.arguments().count();
        if argc == 0 {
            let message = "`string` expects at least `1` argument, got `0`";
            diagnostics.push(Diagnostic::new(message, command.name().offset()));
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    if !is_valid_string_subcommand(token.text()) {
                        let message = format!("unexpected `string` subcommand `{}`", token.text());
                        diagnostics.push(Diagnostic::new(&message, token.offset()));
                    }
                }
                Argument::ParenArg(_) => {
                    let message = "unexpected `string` subcommand";
                    diagnostics.push(Diagnostic::new(message, command.name().offset()));
                }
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
        let (cmake_script, syntax_diags) = parser::parse(&tokens);
        assert!(syntax_diags.is_empty());
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert!(sema_diags[0].message.contains("`string` expects at least `1` argument, got `0`"));
    }

    #[test]
    fn test_invalid_string_invalid_subcommands() {
        let inputs = vec!["string(())", "string((REGEX))", "string(output)"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("unexpected `string` subcommand"));
        }
    }
}
