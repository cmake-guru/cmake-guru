use crate::text_range::TextSize;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u16)]
pub enum SyntaxKind {
    Identifier,
    UnqoutedArgument,
    QuotedArgument,
    BracketArgument,

    OpenParen,  // (
    CloseParen, // )

    LineComment,
    BracketComment,
}

#[derive(Debug, Clone)]
pub struct Token {
    kind: SyntaxKind,
    text: String,
    offset: TextSize,
}

impl Token {
    pub fn new(kind: SyntaxKind, text: impl Into<String>, offset: impl Into<TextSize>) -> Token {
        Token { kind, text: text.into(), offset: offset.into() }
    }

    pub fn kind(&self) -> SyntaxKind {
        self.kind
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn offset(&self) -> TextSize {
        self.offset
    }
}
