use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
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

    pub fn is_comment(&self) -> bool {
        matches!(self, SyntaxKind::LineComment | SyntaxKind::BracketComment)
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

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.start, self.end)
    }
}

#[derive(Debug, Clone, Copy)]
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
