use rowan::{GreenNode, GreenNodeBuilder, Language};

use crate::diagnostic::Diagnostic;
use crate::syntax_kind::{SyntaxKind, Token};
use crate::text_range::TextRange;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CmakeLanguage {}
impl Language for CmakeLanguage {
    type Kind = SyntaxKind;

    fn kind_from_raw(raw: rowan::SyntaxKind) -> SyntaxKind {
        SyntaxKind::from(raw.0)
    }

    fn kind_to_raw(kind: SyntaxKind) -> rowan::SyntaxKind {
        rowan::SyntaxKind(kind.into())
    }
}

pub type SyntaxNode = rowan::SyntaxNode<CmakeLanguage>;
pub type SyntaxToken = rowan::SyntaxToken<CmakeLanguage>;
pub type SyntaxNodeOrToken = rowan::NodeOrToken<SyntaxNode, SyntaxToken>;
pub type SyntaxElement = rowan::SyntaxElement<CmakeLanguage>;
pub type SyntaxNodeChildren = rowan::SyntaxNodeChildren<CmakeLanguage>;
pub type SyntaxElementChildren = rowan::SyntaxElementChildren<CmakeLanguage>;
pub type PreorderWithTokens = rowan::api::PreorderWithTokens<CmakeLanguage>;

#[derive(Default)]
pub struct SyntaxTreeBuilder {
    inner: GreenNodeBuilder<'static>,
    errors: Vec<Diagnostic>,
}

impl SyntaxTreeBuilder {
    pub fn finish(self) -> (GreenNode, Vec<Diagnostic>) {
        let green = self.inner.finish();
        (green, self.errors)
    }

    pub fn token(&mut self, token: &Token) {
        let kind = CmakeLanguage::kind_to_raw(token.kind());
        self.inner.token(kind, token.text())
    }

    pub fn start_node(&mut self, kind: SyntaxKind) {
        let kind = CmakeLanguage::kind_to_raw(kind);
        self.inner.start_node(kind);
    }

    pub fn finish_node(&mut self) {
        self.inner.finish_node();
    }

    pub fn error(&mut self, message: impl Into<String>, text_range: impl Into<TextRange>) {
        self.errors.push(Diagnostic::simple(message, text_range));
    }
}
