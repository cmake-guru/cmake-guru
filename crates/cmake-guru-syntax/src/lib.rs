pub mod ast;
pub mod diagnostic;
pub mod lexer;
pub mod node;
pub mod parser;
pub mod syntax_kind;
pub mod text_range;

pub(crate) mod cursor;
pub(crate) mod event;

use crate::ast::CmakeScript;
use crate::diagnostic::Diagnostic;

pub fn parse_cmake_text(input: &str) -> (CmakeScript, Vec<Diagnostic>) {
    let (tokens, mut diags) = lexer::tokenize(input);
    let (cmake_script, parser_diags) = parser::parse(&tokens);
    diags.extend(parser_diags);
    (cmake_script, diags)
}
