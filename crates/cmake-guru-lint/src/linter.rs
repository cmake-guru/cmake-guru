use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeScript;
use line_index::LineIndex;

pub fn lint(cmake_script: &CmakeScript, line_index: &LineIndex) -> Vec<Diagnostic> {
    Linter::new(cmake_script, line_index).lint_script()
}

pub(crate) struct Linter<'a> {
    pub(crate) script: &'a CmakeScript,
    pub(crate) line_index: &'a LineIndex,
}

impl<'a> Linter<'a> {
    fn new(script: &'a CmakeScript, line_index: &'a LineIndex) -> Linter<'a> {
        Linter { script, line_index }
    }

    fn lint_script(&mut self) -> Vec<Diagnostic> {
        let mut diagnostics = vec![];
        let mut iter = self.script.commands().peekable();

        while let Some(current_command) = iter.next() {
            let name_lowercase = current_command.name_str().to_lowercase();
            let next = iter.peek();

            if let Some(next_command) = next {
                self.check_commands_on_same_line(&current_command, next_command, &mut diagnostics);
                self.check_empty_blocks(&current_command, next_command, &mut diagnostics);
            }

            if name_lowercase.as_str() == "set" {
                self.check_set_command(&current_command, &mut diagnostics)
            }

            self.check_non_target_directives(&current_command, &name_lowercase, &mut diagnostics);
        }
        diagnostics
    }
}
