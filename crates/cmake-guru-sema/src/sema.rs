use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::ast::CmakeCommandNode;
use cmake_guru_syntax::ast::CmakeModule;
use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::syntax_kind::SourceLoc;

use crate::scope::ScopeKind;

pub fn run_semantic_analysis(module: &CmakeModule) -> Result<(), Vec<Diagnostic>> {
    Sema::new(module).check_module()
}

pub(crate) struct Sema<'a> {
    pub(crate) module: &'a CmakeModule,
    pub(crate) scopes: Vec<ScopeKind>,
    pub(crate) scope_source_locs: Vec<SourceLoc>,
}

impl<'a> Sema<'a> {
    fn new(module: &'a CmakeModule) -> Self {
        Sema { module, scopes: vec![], scope_source_locs: vec![] }
    }

    fn check_module(&mut self) -> Result<(), Vec<Diagnostic>> {
        let mut diagnostics = vec![];
        for command_node in self.module.nodes.iter() {
            if let CmakeCommandNode::Command(cmake_command) = command_node {
                self.check_command(cmake_command, &mut diagnostics);
            }
        }
        self.check_closed_blocks(&mut diagnostics);
        if diagnostics.is_empty() { Ok(()) } else { Err(diagnostics) }
    }

    fn check_command(&mut self, command: &CmakeCommand, diagnostics: &mut Vec<Diagnostic>) {
        let command_name_lowercase = &command.name.to_lowercase();
        let command_name = command_name_lowercase.as_str();

        self.check_unexpected_control_flow_command(command, diagnostics);

        if matches!(command_name, "function") {
            self.check_function_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "macro") {
            self.check_macro_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "break" | "continue") {
            self.check_break_or_continue_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "include_guard") {
            self.check_include_guard_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "file") {
            self.check_file_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "list") {
            self.check_list_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "string") {
            self.check_string_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "math") {
            self.check_math_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "add_custom_rule") {
            self.check_add_custom_rule_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "add_executable") {
            self.check_add_executable_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "cmake_policy") {
            self.check_cmake_policy_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "set_property") {
            self.check_set_property_command(command, diagnostics);
            return;
        }

        if matches!(command_name, "cmake_diagnostic") {
            self.check_cmake_diagnostic_command(command, diagnostics);
            return;
        }

        self.check_deprecated_commands(command, diagnostics);
    }
}

pub(crate) fn check_command_args_count(
    command: &CmakeCommand,
    expectec_count: usize,
) -> Result<(), Diagnostic> {
    let actual_count = command.non_comment_args_count();
    if actual_count != expectec_count {
        let message = format!(
            "`{}` command expects `{}` args, but found `{}`",
            command.name, expectec_count, actual_count
        );
        return Err(Diagnostic::new(&message, command.start_loc));
    }
    Ok(())
}
