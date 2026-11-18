use std::fmt;
use std::ops::Deref;

#[derive(Debug, Clone, Copy)]
pub struct TextSize(text_size::TextSize);

impl From<text_size::TextSize> for TextSize {
    fn from(value: text_size::TextSize) -> Self {
        TextSize(value)
    }
}

impl From<TextSize> for text_size::TextSize {
    fn from(value: TextSize) -> text_size::TextSize {
        value.0
    }
}

impl Deref for TextSize {
    type Target = text_size::TextSize;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl fmt::Display for TextSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let raw: u32 = self.0.into();
        write!(f, "{}", raw)
    }
}

impl From<usize> for TextSize {
    fn from(value: usize) -> Self {
        TextSize(text_size::TextSize::new(value as u32))
    }
}

#[derive(Debug, Copy, Clone)]
pub struct TextRange(text_size::TextRange);

impl TextRange {
    pub fn new(
        start: impl Into<text_size::TextSize>,
        end: impl Into<text_size::TextSize>,
    ) -> TextRange {
        TextRange(text_size::TextRange::new(start.into(), end.into()))
    }
}

impl Deref for TextRange {
    type Target = text_size::TextRange;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<TextSize> for TextRange {
    fn from(value: TextSize) -> Self {
        TextRange(text_size::TextRange::new(value.0, value.0))
    }
}

impl fmt::Display for TextRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", TextSize(self.start()), TextSize(self.end()))
    }
}
