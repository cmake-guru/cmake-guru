#[derive(Debug, PartialEq)]
pub enum SyntaxKind {
    Identifier,
    UnqoutedArgument,
    QuotedArgument,

    OpenBracket,        // [
    CloseBracket,       // ]
    DoubleOpenBracket,  // [[
    DoubleCloseBracket, // ]]
    OpenParen,          // (
    CloseParen,         // )

    LineComment,
    BracketComment,
}

impl SyntaxKind {
    pub fn is_argument(&self) -> bool {
        matches!(
            self,
            SyntaxKind::Identifier | SyntaxKind::QuotedArgument | SyntaxKind::UnqoutedArgument
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn point(position: usize) -> Span {
        Span {
            start: position,
            end: position,
        }
    }

    pub fn new(start: usize, end: usize) -> Span {
        Span { start, end }
    }
}

#[derive(Debug)]
pub struct Token<'a> {
    pub kind: SyntaxKind,
    pub text: &'a str,
    pub span: Span,
}

impl<'a> Token<'a> {
    pub fn new(kind: SyntaxKind, span: Span) -> Token<'a> {
        Token {
            kind,
            text: "",
            span,
        }
    }

    pub fn new_with_text(kind: SyntaxKind, text: &'a str, span: Span) -> Token<'a> {
        Token { kind, text, span }
    }
}
