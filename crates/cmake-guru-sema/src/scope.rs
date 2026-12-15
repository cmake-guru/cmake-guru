use core::fmt;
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

#[derive(Debug, Clone, Copy)]
pub(crate) enum SignatureKind {
    Function,
    Macro,
}

impl fmt::Display for SignatureKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SignatureKind::Function => f.write_str("Function"),
            SignatureKind::Macro => f.write_str("Macro"),
        }
    }
}

pub(crate) struct Signature {
    kind: SignatureKind,
    params_count: usize,
}

impl Signature {
    pub(crate) fn new(kind: SignatureKind, params_count: usize) -> Signature {
        Signature { kind, params_count }
    }

    pub(crate) fn kind(&self) -> SignatureKind {
        self.kind
    }

    pub(crate) fn params_count(&self) -> usize {
        self.params_count
    }
}

pub(crate) struct ScopeContext {
    scopes: Vec<(ScopeKind, TextRange)>,
    signatures: HashMap<String, Signature>,
}

impl ScopeContext {
    pub(crate) fn new() -> ScopeContext {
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

    pub(crate) fn add_signature(&mut self, name: String, signatre: Signature) {
        self.signatures.insert(name, signatre);
    }

    pub(crate) fn get_signature(&self, name: &str) -> Option<&Signature> {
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
