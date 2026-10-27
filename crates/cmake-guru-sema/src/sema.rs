use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::ast::CmakeCommandNode;
use cmake_guru_syntax::ast::CmakeModule;
use cmake_guru_syntax::diagnostic::Diagnostic;

pub fn run_semantic_analysis(module: &CmakeModule) -> Result<(), Vec<Diagnostic>> {
    Sema::new(module).check_module()
}

#[derive(Debug, PartialEq)]
pub(crate) enum ScopeKind {
    Global,
    Function,
    Macro,
    Block,
    Loop,
}

pub(crate) struct Sema<'a> {
    pub(crate) module: &'a CmakeModule,
    pub(crate) scopes: Vec<ScopeKind>,
}

impl<'a> Sema<'a> {
    fn new(module: &'a CmakeModule) -> Self {
        Sema {
            module,
            scopes: vec![ScopeKind::Global],
        }
    }

    fn check_module(&mut self) -> Result<(), Vec<Diagnostic>> {
        let mut diagnostics = vec![];
        for command_node in self.module.nodes.iter() {
            match command_node {
                CmakeCommandNode::Command(cmake_command) => {
                    if let Err(command_diagnostics) = &mut self.check_command(cmake_command) {
                        diagnostics.append(command_diagnostics);
                    }
                }
                CmakeCommandNode::Comment(_) => {}
            }
        }

        if diagnostics.is_empty() {
            Ok(())
        } else {
            Err(diagnostics)
        }
    }

    fn check_command(&mut self, command: &CmakeCommand) -> Result<(), Vec<Diagnostic>> {
        let command_name_lowercase = &command.name.to_lowercase();
        let command_name = command_name_lowercase.as_str();
        self.update_current_scope(command_name);

        if matches!(command_name, "break" | "continue") {
            self.check_break_or_continue(command)?;
        }

        Ok(())
    }

    fn update_current_scope(&mut self, command_name: &str) {
        if matches!(command_name, "function") {
            self.scopes.push(ScopeKind::Function);
            return;
        }

        if matches!(command_name, "macro") {
            self.scopes.push(ScopeKind::Macro);
            return;
        }

        if matches!(command_name, "block") {
            self.scopes.push(ScopeKind::Block);
            return;
        }

        if matches!(command_name, "foreach" | "while") {
            self.scopes.push(ScopeKind::Loop);
            return;
        }

        if matches!(
            command_name,
            "endfunction" | "endmacro" | "endblock" | "endforeach" | "endwhile"
        ) {
            assert!(!self.scopes.is_empty());
            self.scopes.pop();
        }
    }
}

pub(crate) fn check_command_args_count(
    command: &CmakeCommand,
    expectec_count: usize,
) -> Result<(), Diagnostic> {
    let actual_count = count_actual_args_count(command);
    if actual_count != expectec_count {
        let message = format!(
            "`{}` command expects `{}` args, but found `{}`",
            command.name, expectec_count, actual_count
        );
        return Err(Diagnostic::new(&message, command.start));
    }
    Ok(())
}

pub(crate) fn count_actual_args_count(command: &CmakeCommand) -> usize {
    let mut count = 0;
    for arg in command.args.iter() {
        if arg.is_argument() {
            count += 1;
        }
    }
    count
}
