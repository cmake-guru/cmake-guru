use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "string";

impl<'a> Sema<'a> {
    pub(crate) fn check_string_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if let Some(signature) = self.scope_context.get_signature(COMMAND_NAME) {
            if signature.params_count() > argc {
                let message = format!(
                    "{} `{}` expects `{}` argument, called with `{}`",
                    signature.kind(),
                    COMMAND_NAME,
                    signature.params_count(),
                    argc
                );
                let loc = command.text_range();
                diagnostics.push(Diagnostic::simple(message, loc));
            }
            return;
        }

        if argc == 0 {
            let message = "`string` expects at least `1` argument, got `0`";
            diagnostics.push(Diagnostic::simple(message, command.text_range()));
            return;
        }

        if let Some(argument) = command.first_arg()
            && !is_valid_string_subcommand(&argument.text())
        {
            let message = format!("unexpected `string` subcommand `{}`", argument.text());
            diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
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
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_empty_string_commands() {
        let input = "string()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message(), "`string` expects at least `1` argument, got `0`");
    }

    #[test]
    fn test_invalid_string_invalid_subcommands() {
        let inputs = vec!["string(())", "string((REGEX))", "string(output)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert_eq!(sema_diags[0].message().contains("unexpected `string` subcommand"), true);
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_string_command() {
        let inputs = vec![
            "
            function(string a b c d)
            endfunction()
            string(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `string` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
