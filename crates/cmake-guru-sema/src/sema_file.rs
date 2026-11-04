use crate::sema::Sema;

use cmake_guru_syntax::ast::CmakeArgument;
use cmake_guru_syntax::ast::CmakeArgumentNode;
use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_file_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.non_comment_args_count();
        if argc == 0 {
            diagnostics
                .push(Diagnostic::new("`file` requires at least a sub-command", command.start_loc));
            return;
        }

        if let Some(CmakeArgumentNode::Argument(argument)) = command.non_comment_arg(0) {
            match argument {
                CmakeArgument::Argument(subcommand, source_loc) => {
                    if !is_valid_file_subcommand(subcommand) {
                        let message = format!("unexpected `file` subcommand `{}`", subcommand);
                        diagnostics.push(Diagnostic::new(&message, *source_loc));
                    }
                }
                CmakeArgument::Group(_) => {
                    let message = "unexpected `file` subcommand";
                    diagnostics.push(Diagnostic::new(message, command.start_loc));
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
        let parser_result = parser::parse(&tokens);
        assert!(parser_result.is_ok());
        let cmake_module = parser_result.unwrap();
        let sema_results = sema::run_semantic_analysis(&cmake_module);
        assert!(sema_results.is_err());
        let diagnostics = sema_results.err().unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].message.contains("`file` requires at least a sub-command"));
    }

    #[test]
    fn test_invalid_file_invalid_subcommand() {
        let inputs = vec!["file(())", "file(A)"];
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
            assert!(diagnostics[0].message.contains("unexpected `file` subcommand"));
        }
    }
}
