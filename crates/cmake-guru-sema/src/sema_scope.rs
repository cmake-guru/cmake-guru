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
