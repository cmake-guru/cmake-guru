use line_index::LineIndex;

use cmake_guru_config::lint_config::LintConfig;
use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeScript;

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
        while let Some(command) = iter.next() {
            let command_name = command.name_str();
            let name_lowercase = command_name.to_lowercase();
            let next = iter.peek();

            if let Some(next_command) = next {
                self.check_commands_on_same_line(&command, next_command, &mut diagnostics);
                self.check_empty_blocks(&command, next_command, &mut diagnostics);
            }

            match name_lowercase.as_str() {
                "set" => self.check_set_command(&command, &mut diagnostics),
                "foreach" => self.check_foreach_command(&command, &mut diagnostics),
                "function" | "macro" => {
                    self.check_callable_name_case(&command, &mut diagnostics);
                    self.check_callable_argument_name_case(&command, &mut diagnostics)
                }
                "endfunction" | "endmacro" | "endforeach" | "endif" | "endwhile" => {
                    self.check_optional_condition_in_control_flow(&command, &mut diagnostics)
                }
                _ => {}
            }

            self.check_command_invocation_name_case(&command, &command_name, &mut diagnostics);
            self.check_non_target_directives(&command, &name_lowercase, &mut diagnostics);
        }

        // File level lint
        self.check_final_newline(&mut diagnostics);

        diagnostics
    }
}
