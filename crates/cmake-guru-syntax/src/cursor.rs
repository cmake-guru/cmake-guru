use crate::text_range::TextRange;
use crate::text_range::TextSize;

pub(crate) struct Cursor<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(input: &'a str) -> Cursor<'a> {
        Cursor { input, pos: 0 }
    }

    #[inline]
    pub(crate) fn peek(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    #[inline]
    pub(crate) fn is_peek(&self, ch: char) -> bool {
        self.input[self.pos..].starts_with(ch)
    }

    #[inline]
    pub(crate) fn is_peek_nth(&self, n: usize, ch: char) -> bool {
        self.input[self.pos..].chars().nth(n) == Some(ch)
    }

    #[inline]
    pub(crate) fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        self.peek()
    }

    #[inline]
    pub(crate) fn slice(&self, start: usize, end: usize) -> &'a str {
        &self.input[start..end]
    }

    #[inline]
    pub(crate) fn advance_by(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.input.len());
    }

    #[inline]
    pub(crate) fn text_size(&self) -> TextSize {
        TextSize::from(self.pos())
    }

    #[inline]
    pub(crate) fn text_range(&self) -> TextRange {
        self.text_size().into()
    }

    #[inline]
    pub(crate) fn pos(&self) -> usize {
        self.pos
    }
}
