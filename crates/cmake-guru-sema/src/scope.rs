use std::collections::HashMap;

use cmake_guru_syntax::TextRange;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ScopeKind {
    Function,
    Macro,
    Block,
    If,
    While,
    Foreach,
}

pub(crate) const ALL_SCOPES_KINDS: &[ScopeKind] = &[
    ScopeKind::Function,
    ScopeKind::Macro,
    ScopeKind::Block,
    ScopeKind::If,
    ScopeKind::Foreach,
    ScopeKind::While,
];

impl ScopeKind {
    pub(crate) fn open_command_name(&self) -> &'static str {
        match self {
            ScopeKind::Function => "function",
            ScopeKind::Macro => "macro",
            ScopeKind::Block => "block",
            ScopeKind::If => "if",
            ScopeKind::While => "while",
            ScopeKind::Foreach => "foreach",
        }
    }

    pub(crate) fn close_command_name(&self) -> &'static str {
        match self {
            ScopeKind::Function => "endfunction",
            ScopeKind::Macro => "endmacro",
            ScopeKind::Block => "endblock",
            ScopeKind::If => "endif",
            ScopeKind::While => "endwhile",
            ScopeKind::Foreach => "endforeach",
        }
    }
}

pub(crate) struct ScopeContext {
    scopes: Vec<(ScopeKind, TextRange)>,
    signatures: HashMap<String, (usize, bool)>,
}

impl ScopeContext {
    pub(crate) fn new() -> Self {
        ScopeContext { scopes: Vec::default(), signatures: HashMap::default() }
    }

    pub(crate) fn scopes(&self) -> &Vec<(ScopeKind, TextRange)> {
        &self.scopes
    }

    pub(crate) fn push_scope(&mut self, kind: ScopeKind, loc: TextRange) {
        self.scopes.push((kind, loc));
    }

    pub(crate) fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub(crate) fn add_signature(&mut self, name: String, args_count: usize, is_function: bool) {
        self.signatures.insert(name, (args_count, is_function));
    }

    pub(crate) fn get_signature(&self, name: &str) -> Option<&(usize, bool)> {
        self.signatures.get(name)
    }

    pub(crate) fn has_enclosing_kind(&self, scope_kind: ScopeKind) -> bool {
        self.scopes.iter().find(|&kind| kind.0 == scope_kind).is_some()
    }

    pub(crate) fn has_enclosing_loop(&self) -> bool {
        self.scopes
            .iter()
            .find(|&kind| matches!(kind.0, ScopeKind::While | ScopeKind::Foreach))
            .is_some()
    }
}
