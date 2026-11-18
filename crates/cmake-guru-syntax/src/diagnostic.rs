use std::fmt;

use crate::text_range::TextRange;

#[derive(Debug)]
pub struct Diagnostic {
    pub message: String,
    pub text_range: TextRange,
}

impl Diagnostic {
    pub fn new(message: impl Into<String>, text_range: impl Into<TextRange>) -> Self {
        Diagnostic { message: message.into(), text_range: text_range.into() }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} -> {}", self.text_range, self.message)
    }
}
