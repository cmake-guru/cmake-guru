use std::fmt;

use crate::syntax_kind::SourceLoc;

#[derive(Debug)]
pub struct Diagnostic {
    pub message: String,
    pub loc: SourceLoc,
}

impl Diagnostic {
    pub fn new(message: &str, loc: SourceLoc) -> Self {
        Diagnostic {
            message: message.to_string(),
            loc,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} -> {}", self.loc, self.message)
    }
}
