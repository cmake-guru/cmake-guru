use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeScript;
use line_index::LineIndex;

use crate::lint_config::LintConfig;

pub fn lint(
    config: &LintConfig,
    cmake_script: &CmakeScript,
    line_index: &LineIndex,
) -> Vec<Diagnostic> {
    Linter::new(config, cmake_script, line_index).lint_script()
}

pub(crate) struct Linter<'a> {
    pub(crate) config: &'a LintConfig,
    pub(crate) script: &'a CmakeScript,
    pub(crate) line_index: &'a LineIndex,
}

impl<'a> Linter<'a> {
    fn new(
        config: &'a LintConfig,
        script: &'a CmakeScript,
        line_index: &'a LineIndex,
    ) -> Linter<'a> {
        Linter { config, script, line_index }
    }

    fn lint_script(&mut self) -> Vec<Diagnostic> {
        let mut diagnostics = vec![];
        let mut iter = self.script.commands().peekable();

        // Command level lint
        while let Some(current_command) = iter.next() {
            let name_lowercase = current_command.name_str().to_lowercase();
            let next = iter.peek();

            if let Some(next_command) = next {
                self.check_commands_on_same_line(&current_command, next_command, &mut diagnostics);
                self.check_empty_blocks(&current_command, next_command, &mut diagnostics);
            }

            match name_lowercase.as_str() {
                "set" => self.check_set_command(&current_command, &mut diagnostics),
                "foreach" => self.check_foreach_command(&current_command, &mut diagnostics),
                "endfunction" | "endmacro" | "endforeach" | "endif" | "endwhile" => self
                    .check_optional_condition_in_control_flow(&current_command, &mut diagnostics),
                _ => {}
            }

            self.check_non_target_directives(&current_command, &name_lowercase, &mut diagnostics);
        }

        // File level lint
        self.check_final_newline(&mut diagnostics);

        diagnostics
    }
}
