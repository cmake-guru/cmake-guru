use crate::sema::Sema;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::Command;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_file_command(&self, command: &Command, diagnostics: &mut Vec<Diagnostic>) {
        let argc = command.arguments().count();
        if argc == 0 {
            let diag =
                Diagnostic::new("`file` requires at least a sub-command", command.name().offset());
            diagnostics.push(diag);
            return;
        }

        if let Some(argument) = command.arguments().next() {
            match argument {
                Argument::SingleArg(token) => {
                    if !is_valid_file_subcommand(token.text()) {
                        let message = format!("unexpected `file` subcommand `{}`", token.text());
                        diagnostics.push(Diagnostic::new(&message, token.offset()));
                    }
                }
                Argument::ParenArg(_) => {
                    let message = "unexpected `file` subcommand";
                    diagnostics.push(Diagnostic::new(message, command.name().offset()));
                }
            }
        }
    }
}

#[inline]
fn is_valid_file_subcommand(subcommand: &str) -> bool {
    matches!(
        subcommand,
        "WRITE"
            | "APPEND"
            | "DOWNLOAD"
            | "UPLOAD"
            | "READ"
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
            | "STRINGS"
            | "GLOB"
            | "GLOB_RECURSE"
            | "MAKE_DIRECTORY"
            | "RENAME"
            | "COPY_FILE"
            | "REMOVE"
            | "REMOVE_RECURSE"
            | "COPY"
            | "INSTALL"
            | "DIFFERENT"
            | "RPATH_CHANGE"
            | "CHRPATH"
            | "RPATH_SET"
            | "RPATH_CHECK"
            | "RPATH_REMOVE"
            | "READ_ELF"
            | "READ_MACHO"
            | "REAL_PATH"
            | "RELATIVE_PATH"
            | "TO_CMAKE_PATH"
            | "TO_NATIVE_PATH"
            | "TOUCH"
            | "TOUCH_NOCREATE"
            | "TIMESTAMP"
            | "GENERATE"
            | "LOCK"
            | "SIZE"
            | "READ_SYMLINK"
            | "CREATE_LINK"
            | "GET_RUNTIME_DEPENDENCIES"
            | "CONFIGURE"
            | "ARCHIVE_CREATE"
            | "ARCHIVE_EXTRACT"
            | "CHMOD"
            | "CHMOD_RECURSE"
    )
}

#[cfg(test)]
mod tests {
    use crate::sema;
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    #[test]
    fn test_invalid_file_commands_with_no_args() {
        let input = "file()";
        let tokens_result = lexer::tokenize(input);
        assert!(tokens_result.is_ok());
        let tokens = tokens_result.unwrap();
        let (cmake_script, syntax_diags) = parser::parse(&tokens);
        assert!(syntax_diags.is_empty());
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert!(sema_diags[0].message.contains("`file` requires at least a sub-command"));
    }

    #[test]
    fn test_invalid_file_invalid_subcommand() {
        let inputs = vec!["file(())", "file(A)"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, syntax_diags) = parser::parse(&tokens);
            assert!(syntax_diags.is_empty());
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message.contains("unexpected `file` subcommand"));
        }
    }
}
