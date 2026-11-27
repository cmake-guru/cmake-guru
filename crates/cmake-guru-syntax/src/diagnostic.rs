use std::fmt;

use crate::text_range::TextRange;

#[derive(Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum DiagnosticTag {
    DEPRECATED,
}

#[derive(Debug)]
pub struct Diagnostic {
    message: String,
    text_range: TextRange,
    tag: Option<DiagnosticTag>,
}

impl Diagnostic {
    pub fn new(
        message: impl Into<String>,
        text_range: impl Into<TextRange>,
        tag: Option<DiagnosticTag>,
    ) -> Self {
        Self { message: message.into(), text_range: text_range.into(), tag }
    }

    pub fn simple(message: impl Into<String>, text_range: impl Into<TextRange>) -> Self {
        Diagnostic { message: message.into(), text_range: text_range.into(), tag: None }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn text_range(&self) -> TextRange {
        self.text_range
    }

    pub fn has_deprecated_tag(&self) -> bool {
        self.tag == Some(DiagnosticTag::DEPRECATED)
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} -> {}", self.text_range, self.message)
    }
}
