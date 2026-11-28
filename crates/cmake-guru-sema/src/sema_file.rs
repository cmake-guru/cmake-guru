use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "file";

impl<'a> Sema<'a> {
    pub(crate) fn check_file_command(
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
            let diag =
                Diagnostic::simple("`file` requires at least a sub-command", command.text_range());
            diagnostics.push(diag);
            return;
        }

        if let Some(argument) = command.first_arg()
            && !is_valid_file_subcommand(&argument.text())
        {
            let message = format!("unexpected `file` subcommand `{}`", argument.text());
            diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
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
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_file_commands_with_no_args() {
        let input = "file()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message(), "`file` requires at least a sub-command");
    }

    #[test]
    fn test_invalid_file_invalid_subcommand() {
        let inputs = vec!["file(())", "file(A)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("unexpected `file` subcommand"));
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_file_command() {
        let inputs = vec![
            "
            function(file a b c d)
            endfunction()
            file(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `file` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
