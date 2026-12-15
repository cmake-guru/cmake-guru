use std::fmt;
use std::ops::Deref;

#[derive(Debug, Clone, Copy)]
pub struct TextSize(rowan::TextSize);

impl From<rowan::TextSize> for TextSize {
    fn from(value: rowan::TextSize) -> TextSize {
        TextSize(value)
    }
}

impl From<TextSize> for rowan::TextSize {
    fn from(value: TextSize) -> rowan::TextSize {
        value.0
    }
}

impl Deref for TextSize {
    type Target = rowan::TextSize;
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
    fn from(value: usize) -> TextSize {
        TextSize(rowan::TextSize::new(value as u32))
    }
}

#[derive(Debug, Copy, Clone)]
pub struct TextRange(rowan::TextRange);

impl TextRange {
    pub fn new(start: impl Into<rowan::TextSize>, end: impl Into<rowan::TextSize>) -> TextRange {
        TextRange(rowan::TextRange::new(start.into(), end.into()))
    }
}

impl Deref for TextRange {
    type Target = rowan::TextRange;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<TextSize> for TextRange {
    fn from(value: TextSize) -> TextRange {
        TextRange(rowan::TextRange::new(value.0, value.0))
    }
}

impl From<rowan::TextRange> for TextRange {
    fn from(value: rowan::TextRange) -> TextRange {
        TextRange(value)
    }
}

impl From<TextRange> for rowan::TextRange {
    fn from(value: TextRange) -> rowan::TextRange {
        value.0
    }
}

impl fmt::Display for TextRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", TextSize(self.start()), TextSize(self.end()))
    }
}
