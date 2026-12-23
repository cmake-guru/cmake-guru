use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_tree::CmakeCommand;
use cmake_guru_syntax::syntax_tree::CmakeScript;

use crate::scope::ScopeContext;
use crate::scope::SignatureKind;

pub fn sema(script: &CmakeScript) -> Vec<Diagnostic> {
    Sema::new(script).check_script()
}

pub(crate) struct Sema<'a> {
    pub(crate) script: &'a CmakeScript,
    pub(crate) scope_context: ScopeContext,
    pub(crate) is_cmake_minimum_required_called: bool,
}

impl<'a> Sema<'a> {
    fn new(script: &'a CmakeScript) -> Sema<'a> {
        Sema { script, scope_context: ScopeContext::new(), is_cmake_minimum_required_called: false }
    }

    fn check_script(&mut self) -> Vec<Diagnostic> {
        let mut diagnostics = vec![];
        for command in self.script.commands() {
            self.check_command(&command, &mut diagnostics);
        }
        self.check_closed_blocks(&mut diagnostics);
        diagnostics
    }

    fn check_command(&mut self, command: &CmakeCommand, diagnostics: &mut Vec<Diagnostic>) {
        let command_name_lowercase = &command.name_str().to_lowercase();
        let command_name = command_name_lowercase.as_str();

        self.check_unexpected_control_flow_command(command, diagnostics);
        match command_name {
            // Scripting commands
            "function" => {
                self.check_callable_command(command, SignatureKind::Function, diagnostics)
            }
            "macro" => self.check_callable_command(command, SignatureKind::Macro, diagnostics),
            "foreach" => self.check_foreach_command(command, diagnostics),
            "break" | "continue" => self.check_break_or_continue_command(command, diagnostics),

            "include_guard" => self.check_include_guard_command(command, diagnostics),
            "file" => self.check_file_command(command, diagnostics),
            "list" => self.check_list_command(command, diagnostics),
            "string" => self.check_string_command(command, diagnostics),
            "math" => self.check_math_command(command, diagnostics),
            "cmake_path" => self.check_cmake_path_command(command, diagnostics),
            "cmake_policy" => self.check_cmake_policy_command(command, diagnostics),
            "set_property" => self.check_set_property_command(command, diagnostics),
            "cmake_diagnostic" => self.check_cmake_diagnostic_command(command, diagnostics),
            "message" => self.check_message_command(command, diagnostics),
            "option" => self.check_option_command(command, diagnostics),
            "set" => self.check_set_command(command, diagnostics),
            "unset" => self.check_unset_command(command, diagnostics),
            "cmake_parse_arguments" => {
                self.check_cmake_parse_arguments_command(command, diagnostics)
            }
            "cmake_minimum_required" => {
                self.check_cmake_minimum_required_command(command, diagnostics)
            }

            // Project commands
            "add_subdirectory" => self.check_add_subdirectory(command, diagnostics),
            "project" => self.check_project_command(command, diagnostics),
            "add_custom_rule" => self.check_add_custom_rule_command(command, diagnostics),
            "add_executable" => self.check_add_executable_command(command, diagnostics),
            "enable_testing" => self.check_enable_testing_command(command, diagnostics),
            "enable_language" => self.check_enable_language_command(command, diagnostics),
            "set_target_properties" => {
                self.check_set_target_properties_command(command, diagnostics)
            }
            "include_regular_expression" => {
                self.check_include_regular_expression_command(command, diagnostics)
            }
            "export" => self.check_export_command(command, diagnostics),
            "try_compile" => self.check_try_compile_command(command, diagnostics),

            // General command checks
            _ => {
                self.check_command_invocation(command, command_name, diagnostics);
                self.check_deprecated_commands(command, diagnostics);
            }
        };
    }

    pub(crate) fn check_user_defnined_command(
        &self,
        command: &CmakeCommand,
        command_name: &str,
        argc: usize,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> bool {
        // CMake requires the invoke command to have at least same number of signature arguments
        if let Some(signature) = self.scope_context.get_signature(command_name) {
            if signature.params_count() > argc {
                let message = format!(
                    "{} `{}` expects `{}` argument, called with `{}`",
                    signature.kind(),
                    command_name,
                    signature.params_count(),
                    argc
                );
                let loc = command.text_range();
                diagnostics.push(Diagnostic::simple(message, loc));
            }
            return true;
        }
        false
    }
}
