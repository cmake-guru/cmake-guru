#[derive(Debug, Default)]
pub struct LintConfig {
    lint_empty_blocks: bool,
    lint_final_newline: bool,
    lint_non_target_directive: bool,
    lint_set: bool,
    lint_multi_commands_on_same_line: bool,
    lint_control_flow_optional_argument: bool,
}

impl LintConfig {
    pub fn new() -> LintConfig {
        LintConfig {
            lint_empty_blocks: true,
            lint_final_newline: true,
            lint_non_target_directive: true,
            lint_set: true,
            lint_multi_commands_on_same_line: true,
            lint_control_flow_optional_argument: true,
        }
    }

    pub fn lint_empty_blocks(&self) -> bool {
        self.lint_empty_blocks
    }

    pub fn lint_final_newline(&self) -> bool {
        self.lint_final_newline
    }

    pub fn lint_non_target_directive(&self) -> bool {
        self.lint_non_target_directive
    }

    pub fn lint_set(&self) -> bool {
        self.lint_set
    }

    pub fn lint_multi_commands_on_same_line(&self) -> bool {
        self.lint_multi_commands_on_same_line
    }

    pub fn lint_control_flow_optional_argument(&self) -> bool {
        self.lint_control_flow_optional_argument
    }

    pub fn enable_lint_empty_blocks(&mut self, enable: bool) {
        self.lint_empty_blocks = enable;
    }

    pub fn enable_lint_final_newline(&mut self, enable: bool) {
        self.lint_final_newline = enable;
    }

    pub fn enable_lint_non_target_directive(&mut self, enable: bool) {
        self.lint_non_target_directive = enable;
    }

    pub fn enable_lint_set(&mut self, enable: bool) {
        self.lint_set = enable;
    }

    pub fn enable_lint_multi_commands_on_same_line(&mut self, enable: bool) {
        self.lint_multi_commands_on_same_line = enable;
    }

    pub fn enable_lint_control_flow_optional_argument(&mut self, enable: bool) {
        self.lint_control_flow_optional_argument = enable;
    }
}
