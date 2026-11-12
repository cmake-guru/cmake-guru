use cmake_guru_syntax::ast::CmakeScript;
use cmake_guru_syntax::diagnostic::Diagnostic;

pub fn lint(script: &CmakeScript) -> Vec<Diagnostic> {
    Linter::new(script).lint_script()
}

pub(crate) struct Linter<'a> {
    pub(crate) script: &'a CmakeScript,
}

impl<'a> Linter<'a> {
    fn new(script: &'a CmakeScript) -> Linter<'a> {
        Linter { script }
    }

    fn lint_script(&mut self) -> Vec<Diagnostic> {
        let mut diagnostics = vec![];
        let mut iter = self.script.commands().peekable();
        while let Some(current) = iter.next() {
            let next = iter.peek();
            self.check_commands_on_same_line(current, next, &mut diagnostics);
        }
        diagnostics
    }
}
