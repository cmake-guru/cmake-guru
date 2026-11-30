use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeArgument;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

const COMMAND_NAME: &str = "cmake_policy";

impl<'a> Sema<'a> {
    pub(crate) fn check_cmake_policy_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let argc = command.args_count();
        if self.check_user_defnined_command(command, COMMAND_NAME, argc, diagnostics) {
            return;
        }

        if argc == 0 {
            let message = "`cmake_poilicy` expects at least `1` argument";
            diagnostics.push(Diagnostic::simple(message, command.text_range()));
            return;
        }

        if let Some(argument) = command.first_arg() {
            if !is_valid_cmake_policy_mode(&argument.text()) {
                let message = format!("unexpected first argument `{}`", argument.text());
                diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
                return;
            }

            let argument_text = argument.text();
            if argc > 1 && matches!(argument_text.as_str(), "PUSH" | "POP") {
                let message = format!(
                    "cmake_poilicy({}) expect no addtional arguments other than the {}",
                    argument.text(),
                    argument.text()
                );
                diagnostics.push(Diagnostic::simple(&message, argument.text_range()));
                return;
            }

            if argument_text.as_str() == "SET" {
                handle_set_mode(command, &argument, argc, diagnostics)
            }
        }
    }
}

fn handle_set_mode(
    command: &CmakeCommand,
    mode: &CmakeArgument,
    argc: usize,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if argc != 3 {
        let message = "SET must be given exactly 2 additional arguments.";
        diagnostics.push(Diagnostic::simple(message, mode.text_range()));
        return;
    }

    if let Some(policy_id) = command.args().nth(1) {
        let id = policy_id.text();
        if !id.starts_with("CMP") {
            let message = "Policy must start with `CMP`";
            diagnostics.push(Diagnostic::simple(message, policy_id.text_range()));
        }
    }

    if let Some(policy_status) = command.args().nth(2) {
        let status = policy_status.text();
        if !matches!(status.as_str(), "OLD" | "NEW") {
            let message = format!("SET given unrecognized policy status `{}`", status);
            diagnostics.push(Diagnostic::simple(message, policy_status.text_range()));
        }
    }
}

#[inline]
fn is_valid_cmake_policy_mode(mode: &str) -> bool {
    matches!(mode, "SET" | "GET" | "PUSH" | "POP" | "VERSION" | "GET_WARNING" | "ISSUE_WARNING")
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    #[test]
    fn test_invalid_cmake_policy_with_mempty_args() {
        let input = "cmake_policy()";
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);
        let sema_diags = sema::sema(&cmake_script);
        assert_eq!(sema_diags.len(), 1);
        assert_str_eq!(sema_diags[0].message(), "`cmake_poilicy` expects at least `1` argument");
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_first_argument() {
        let inputs = vec!["cmake_policy(A)", "cmake_policy(B)", "cmake_policy((POP))"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("unexpected first argument"));
        }
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_set_argc() {
        let inputs = vec!["cmake_policy(SET)", "cmake_policy(SET OLD)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "SET must be given exactly 2 additional arguments.";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_set_policy_id() {
        let inputs = vec!["cmake_policy(SET 0182 NEW)", "cmake_policy(SET 0182 OLD)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Policy must start with `CMP`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_set_status() {
        let inputs = vec!["cmake_policy(SET CMP0182 ON)", "cmake_policy(SET CMP0182 OFF)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "SET given unrecognized policy status";
            assert!(sema_diags[0].message().contains(message));
        }
    }

    #[test]
    fn test_invalid_cmake_policy_invalid_extra_arguments_after_push_pop() {
        let inputs = vec!["cmake_policy(PUSH 1)", "cmake_policy(POP 1)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(
                sema_diags[0].message().contains("expect no addtional arguments other than the")
            );
        }
    }

    #[test]
    fn test_invalid_call_to_overrided_cmake_policy_command() {
        let inputs = vec![
            "
            function(cmake_policy a b c d)
            endfunction()
            cmake_policy(a b)
            ",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let message = "Function `cmake_policy` expects `4` argument, called with `2`";
            assert_str_eq!(sema_diags[0].message(), message);
        }
    }
}
