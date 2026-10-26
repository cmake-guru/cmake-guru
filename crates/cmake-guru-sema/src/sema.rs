use cmake_guru_syntax::ast::CmakeCommand;
use cmake_guru_syntax::ast::CmakeCommandNode;
use cmake_guru_syntax::ast::CmakeModule;
use cmake_guru_syntax::diagnostic::Diagnostic;

pub fn run_semantic_analysis(module: &CmakeModule) -> Result<(), Vec<Diagnostic>> {
    Sema::new(module).check_module()
}

#[derive(Debug, PartialEq)]
enum ScopeKind {
    Global,
    Function,
    Loop,
}

struct Sema<'a> {
    module: &'a CmakeModule,
    scopes: Vec<ScopeKind>,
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

    fn check_break_or_continue(&self, command: &CmakeCommand) -> Result<(), Vec<Diagnostic>> {
        let mut diagnostics: Vec<Diagnostic> = vec![];

        // Check that break and continue statements are used inside correct scope
        let current_scope = self.scopes.last().unwrap();
        if ScopeKind::Loop.ne(current_scope) {
            let message = format!("`{}` outside of loop", command.name);
            let diag = Diagnostic::new(&message, command.start);
            diagnostics.push(diag);
        }

        if diagnostics.is_empty() {
            Ok(())
        } else {
            Err(diagnostics)
        }
    }

    fn update_current_scope(&mut self, command_name: &str) {
        if matches!(command_name, "function") {
            self.scopes.push(ScopeKind::Function);
            return;
        }

        if matches!(command_name, "foreach" | "while") {
            self.scopes.push(ScopeKind::Loop);
            return;
        }

        if matches!(command_name, "endfunction" | "endforeach" | "endwhile") {
            assert!(!self.scopes.is_empty());
            self.scopes.pop();
        }
    }
}
