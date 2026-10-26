use crate::sema::ScopeKind;
use crate::sema::Sema;
use crate::sema::check_command_args_count;

use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::diagnostic::Diagnostic;

impl<'a> Sema<'a> {
    pub(crate) fn check_break_or_continue(
        &self,
        command: &CmakeCommand,
    ) -> Result<(), Vec<Diagnostic>> {
        let mut diagnostics: Vec<Diagnostic> = vec![];

        // Check that break and continue statements are used inside correct scope
        let current_scope = self.scopes.last().unwrap();
        if ScopeKind::Loop.ne(current_scope) {
            let message = format!("`{}` outside of loop", command.name);
            let diag = Diagnostic::new(&message, command.start);
            diagnostics.push(diag);
        }

        // Check that break and continue command called with 0 actual arguments (comments ignored)
        const EXPECTED_ARGUMENTS_COUNT: usize = 0;
        if let Err(diagnostic) = check_command_args_count(command, EXPECTED_ARGUMENTS_COUNT) {
            diagnostics.push(diagnostic);
        }

        if diagnostics.is_empty() {
            Ok(())
        } else {
            Err(diagnostics)
        }
    }
}
