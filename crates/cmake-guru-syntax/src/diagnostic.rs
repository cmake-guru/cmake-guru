use std::fmt;

use crate::text_range::TextRange;

#[derive(Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum DiagnosticTag {
    DEPRECATED,
}

#[derive(Debug)]
pub struct Diagnostic {
    /// The main diagnostic message
    message: String,
    /// Source range of the diagnostic
    text_range: TextRange,
    /// should be used to show changes the user can possibly make to fix the problem.
    help: Option<String>,
    /// To mark the command/variable as deprecated
    tag: Option<DiagnosticTag>,
}

impl Diagnostic {
    pub fn new(
        message: impl Into<String>,
        text_range: impl Into<TextRange>,
        help: Option<String>,
        tag: Option<DiagnosticTag>,
    ) -> Diagnostic {
        Diagnostic { message: message.into(), text_range: text_range.into(), help, tag }
    }

    pub fn simple(message: impl Into<String>, text_range: impl Into<TextRange>) -> Diagnostic {
        Diagnostic { message: message.into(), text_range: text_range.into(), help: None, tag: None }
    }

    pub fn set_help(&mut self, help: impl Into<String>) {
        self.help = Some(help.into())
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn text_range(&self) -> TextRange {
        self.text_range
    }

    pub fn help(&self) -> Option<&String> {
        self.help.as_ref()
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
