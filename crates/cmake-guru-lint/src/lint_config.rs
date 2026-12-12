use std::fmt;

use serde::Deserialize;
use serde::Serialize;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LintConfig {
    #[serde(default = "default_ignored")]
    command_invocation_name_case: CaseStyle,

    #[serde(default = "default_ignored")]
    callable_argument_name_case: CaseStyle,

    #[serde(default = "default_true")]
    empty_blocks: bool,

    #[serde(default = "default_true")]
    missing_final_newline: bool,

    #[serde(default = "default_true")]
    use_non_target_directive: bool,

    #[serde(default = "default_true")]
    use_set_to_unset_variable: bool,

    #[serde(default = "default_true")]
    multi_commands_on_same_line: bool,

    #[serde(default = "default_true")]
    use_optional_argument_in_control_flow: bool,

    #[serde(default = "default_true")]
    use_range_identifier_in_foreach: bool,
}

impl Default for LintConfig {
    fn default() -> LintConfig {
        LintConfig {
            command_invocation_name_case: CaseStyle::Ignore,
            callable_argument_name_case: CaseStyle::Ignore,

            empty_blocks: true,
            missing_final_newline: true,
            use_non_target_directive: true,
            use_set_to_unset_variable: true,
            multi_commands_on_same_line: true,
            use_optional_argument_in_control_flow: true,
            use_range_identifier_in_foreach: true,
        }
    }
}

impl LintConfig {
    pub fn new_disabled() -> LintConfig {
        LintConfig {
            command_invocation_name_case: CaseStyle::Ignore,
            callable_argument_name_case: CaseStyle::Ignore,
            empty_blocks: false,
            missing_final_newline: false,
            use_non_target_directive: false,
            use_set_to_unset_variable: false,
            multi_commands_on_same_line: false,
            use_optional_argument_in_control_flow: false,
            use_range_identifier_in_foreach: false,
        }
    }

    pub fn command_invocation_name_case_style(&self) -> CaseStyle {
        self.command_invocation_name_case
    }

    pub fn callable_argument_name_case_style(&self) -> CaseStyle {
        self.callable_argument_name_case
    }

    pub fn check_empty_blocks(&self) -> bool {
        self.empty_blocks
    }

    pub fn check_missing_final_newline(&self) -> bool {
        self.missing_final_newline
    }

    pub fn check_use_non_target_directive(&self) -> bool {
        self.use_non_target_directive
    }

    pub fn check_use_set_to_unset_variable(&self) -> bool {
        self.use_set_to_unset_variable
    }

    pub fn check_multi_commands_on_same_line(&self) -> bool {
        self.multi_commands_on_same_line
    }

    pub fn check_use_optional_argument_in_control_flow(&self) -> bool {
        self.use_optional_argument_in_control_flow
    }

    pub fn use_range_identifier_in_foreach(&self) -> bool {
        self.use_range_identifier_in_foreach
    }

    pub fn set_command_invocation_name_case(&mut self, case: CaseStyle) {
        self.command_invocation_name_case = case
    }

    pub fn set_callable_argument_name_case(&mut self, case: CaseStyle) {
        self.callable_argument_name_case = case
    }

    pub fn enable_empty_blocks_check(&mut self, enable: bool) {
        self.empty_blocks = enable;
    }

    pub fn enable_missing_final_newline_check(&mut self, enable: bool) {
        self.missing_final_newline = enable;
    }

    pub fn enable_use_non_target_directive_check(&mut self, enable: bool) {
        self.use_non_target_directive = enable;
    }

    pub fn enable_use_set_to_unset_variable_check(&mut self, enable: bool) {
        self.use_set_to_unset_variable = enable;
    }

    pub fn enable_multi_commands_on_same_line_check(&mut self, enable: bool) {
        self.multi_commands_on_same_line = enable;
    }

    pub fn enable_use_optional_argument_in_control_flow_check(&mut self, enable: bool) {
        self.use_optional_argument_in_control_flow = enable;
    }

    pub fn enable_use_range_identifier_in_foreach(&mut self, enable: bool) {
        self.use_range_identifier_in_foreach = enable;
    }
}

fn default_ignored() -> CaseStyle {
    CaseStyle::Ignore
}

fn default_true() -> bool {
    true
}

#[derive(Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CaseStyle {
    #[default]
    #[serde(alias = "ignore")]
    Ignore,
    #[serde(alias = "upcase", alias = "upper_case")]
    Upper,
    #[serde(alias = "lowercase", alias = "lower_case")]
    Lower,
}

impl CaseStyle {
    pub fn is_matches_styles(&self, text: &String) -> bool {
        match self {
            CaseStyle::Ignore => true,
            CaseStyle::Upper => text.eq(&text.to_uppercase()),
            CaseStyle::Lower => text.eq(&text.to_lowercase()),
        }
    }
}

impl fmt::Display for CaseStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            CaseStyle::Ignore => "none",
            CaseStyle::Upper => "upper_case",
            CaseStyle::Lower => "lower_case",
        };
        f.write_str(name)
    }
}
