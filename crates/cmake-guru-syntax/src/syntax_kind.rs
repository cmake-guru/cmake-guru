use crate::text_range::TextSize;

#[derive(Debug, Clone, Copy, Ord, PartialOrd, Eq, PartialEq, Hash)]
#[allow(non_camel_case_types)]
#[repr(u16)]
pub enum SyntaxKind {
    // Node
    SCRIPT,
    COMMAND,
    ARGUMENT,

    // Tokens
    IDENT,
    QUOTED_ARGUMENT,
    UNQUOTED_ARGUMENT,
    BRACKET_ARGUMENT,

    L_PAREN, // (
    R_PAREN, // )

    LINE_COMMENT,
    BRACKET_COMMENT,

    NEW_LINE,
    WHITESPACE,

    #[doc(hidden)]
    __LAST,
}

impl SyntaxKind {
    pub fn is_argument(&self) -> bool {
        matches!(
            self,
            SyntaxKind::ARGUMENT
                | SyntaxKind::IDENT
                | SyntaxKind::QUOTED_ARGUMENT
                | SyntaxKind::UNQUOTED_ARGUMENT
                | SyntaxKind::BRACKET_ARGUMENT
        )
    }

    pub fn is_comment(&self) -> bool {
        matches!(self, SyntaxKind::LINE_COMMENT | SyntaxKind::BRACKET_COMMENT)
    }

    pub fn is_line_or_whitespace(&self) -> bool {
        matches!(self, SyntaxKind::NEW_LINE | SyntaxKind::WHITESPACE)
    }
}

impl From<SyntaxKind> for rowan::SyntaxKind {
    fn from(kind: SyntaxKind) -> rowan::SyntaxKind {
        Self(kind as u16)
    }
}

impl From<u16> for SyntaxKind {
    #[inline]
    fn from(d: u16) -> SyntaxKind {
        assert!(d <= (SyntaxKind::__LAST as u16));
        unsafe { std::mem::transmute::<u16, SyntaxKind>(d) }
    }
}

impl From<SyntaxKind> for u16 {
    #[inline]
    fn from(k: SyntaxKind) -> u16 {
        k as u16
    }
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
