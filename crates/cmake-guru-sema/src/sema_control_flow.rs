use crate::scope::ALL_SCOPES_KINDS;
use crate::scope::ScopeKind;
use crate::sema::Sema;

use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;

impl<'a> Sema<'a> {
    pub(crate) fn check_unexpected_control_flow_command(
        &mut self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let command_name_lowercase = &command.name().text().to_lowercase();
        let command_name = command_name_lowercase.as_str();

        // Check that `else` and `elseif` commands are called in IF ... ENDIF structure
        if matches!(command_name, "else" | "elseif")
            && !self.scope_context.has_enclosing_kind(ScopeKind::If)
        {
            let message = format!(
                "An `{}` command was found outside of a proper IF ENDIF structure",
                command_name,
            );
            diagnostics.push(Diagnostic::simple(&message, command.text_range()));
            return;
        }

        // Check pairs of open and close scope commands
        for scope_kind in ALL_SCOPES_KINDS.iter() {
            // Track scope open command
            if command_name == scope_kind.open_command_name() {
                self.scope_context.push_scope(*scope_kind, command.text_range());
                return;
            }

            // Check scope close command
            if command_name == scope_kind.close_command_name() {
                if !self.scope_context.has_enclosing_kind(*scope_kind) {
                    let message = format!(
                        "Calling `{}()` command outside direct inclosing {} command",
                        scope_kind.close_command_name(),
                        scope_kind.open_command_name()
                    );
                    diagnostics.push(Diagnostic::simple(&message, command.text_range()));
                    return;
                }

                self.scope_context.pop_scope();
                return;
            }
        }
    }

    pub(crate) fn check_closed_blocks(&mut self, diagnostics: &mut Vec<Diagnostic>) {
        for (scope_kind, loc) in self.scope_context.scopes().iter() {
            let message = format!(
                "Missing `{}()` command for `{}` command",
                scope_kind.close_command_name(),
                scope_kind.open_command_name()
            );
            diagnostics.push(Diagnostic::simple(&message, *loc));
        }
    }

    pub(crate) fn check_break_or_continue_command(
        &self,
        command: &CmakeCommand,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        // Check that break and continue command called with 0 actual arguments (comments ignored)
        let argc = command.args_count();
        if argc != 0 {
            let message = format!(
                "The `{}` command does not accept any arguments",
                command.name().text().to_uppercase()
            );
            diagnostics.push(Diagnostic::simple(&message, command.text_range()));
        }

        // Check that break and continue statements are used inside a loop scope
        if !self.scope_context.has_enclosing_loop() {
            let message = format!("`{}` outside of loop", command.name_str());
            let diag = Diagnostic::simple(&message, command.text_range());
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::sema;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_invalid_end_command_for_scopes() {
        let inputs = vec![
            "function(name)",
            "block()",
            "if(condition)",
            "while(condition)",
            "foreach(i a b c)",
        ];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("Missing"));
        }
    }

    #[test]
    fn test_invalid_else_elseif_outside_if_endif_scopes() {
        let inputs = vec!["else()", "elseif()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            let expected_message = "command was found outside of a proper IF ENDIF structure";
            assert!(sema_diags[0].message().contains(expected_message));
        }
    }

    #[test]
    fn test_invalid_break_and_continue_outside_loop() {
        let inputs = vec!["continue()", "break()"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 1);
            assert!(sema_diags[0].message().contains("outside of loop"));
        }
    }

    #[test]
    fn test_invalid_break_and_continue_arguments() {
        let inputs = vec!["continue(1)", "break(1)"];
        for input in inputs {
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let sema_diags = sema::sema(&cmake_script);
            assert_eq!(sema_diags.len(), 2);
            let expected_message = "command does not accept any arguments";
            assert!(sema_diags[0].message().contains(expected_message));
        }
    }
}
