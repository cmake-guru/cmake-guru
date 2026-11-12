use std::cmp;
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
pub struct SourceLoc {
    start: Position,
    end: Position,
}

impl SourceLoc {
    #[inline]
    pub fn range(start: Position, end: Position) -> SourceLoc {
        SourceLoc { start, end }
    }

    pub fn start(&self) -> Position {
        self.start
    }

    pub fn end(&self) -> Position {
        self.end
    }

    pub fn cover(self, other: SourceLoc) -> SourceLoc {
        let start = cmp::min(self.start(), other.start());
        let end = cmp::max(self.end(), other.end());
        SourceLoc::range(start, end)
    }

    pub fn is_one_line(&self) -> bool {
        self.start.line == self.end.line
    }
}

impl From<Position> for SourceLoc {
    #[inline]
    fn from(value: Position) -> Self {
        SourceLoc::range(value, value)
    }
}

impl PartialEq<SourceLoc> for SourceLoc {
    fn eq(&self, other: &SourceLoc) -> bool {
        self.start == other.start && self.end == other.end
    }
}

impl fmt::Display for SourceLoc {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.start, self.end)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    line: u32,
    column: u32,
}

impl Position {
    pub fn new(line: u32, column: u32) -> Position {
        Position { line, column }
    }

    pub fn line(&self) -> u32 {
        self.line
    }

    pub fn column(&self) -> u32 {
        self.column
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    kind: SyntaxKind,
    text: String,
    loc: SourceLoc,
}

impl Token {
    pub fn new(kind: SyntaxKind, text: String, loc: SourceLoc) -> Token {
        Token { kind, text, loc }
    }

    pub fn kind(&self) -> SyntaxKind {
        self.kind
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn loc(&self) -> SourceLoc {
        self.loc
    }
}
