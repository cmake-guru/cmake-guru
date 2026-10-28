use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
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
pub enum SourceLoc {
    Position(Position),
    Range(Range),
}

impl SourceLoc {
    pub fn position(line: u32, column: u32) -> Self {
        SourceLoc::Position(Position::new(line, column))
    }

    pub fn range(start: Position, end: Position) -> Self {
        SourceLoc::Range(Range::new(start, end))
    }
}

impl PartialEq<SourceLoc> for SourceLoc {
    fn eq(&self, other: &SourceLoc) -> bool {
        match (self, other) {
            (Self::Position(first), Self::Position(second)) => first == second,
            (Self::Range(first), Self::Range(second)) => {
                first.start == second.start && first.end == second.end
            }
            _ => false,
        }
    }
}

impl fmt::Display for SourceLoc {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SourceLoc::Position(position) => write!(f, "{}", position),
            SourceLoc::Range(range) => write!(f, "{}", range),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}

impl Position {
    pub fn new(line: u32, column: u32) -> Position {
        Position { line, column }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

impl PartialEq<Position> for Position {
    fn eq(&self, other: &Position) -> bool {
        self.line == other.line && self.column == other.column
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

impl Range {
    pub fn new(start: Position, end: Position) -> Range {
        Range { start, end }
    }
}

impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.start, self.end)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Token<'a> {
    pub kind: SyntaxKind,
    pub text: &'a str,
    pub loc: SourceLoc,
}

impl<'a> Token<'a> {
    pub fn new(kind: SyntaxKind, loc: SourceLoc) -> Token<'a> {
        Token {
            kind,
            text: "",
            loc,
        }
    }

    pub fn new_with_text(kind: SyntaxKind, text: &'a str, loc: SourceLoc) -> Token<'a> {
        Token { kind, text, loc }
    }
}
