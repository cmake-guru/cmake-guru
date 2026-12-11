pub mod diagnostic;
pub mod lexer;
pub mod parser;
pub mod syntax_kind;
pub mod syntax_node;
pub mod syntax_tree;
pub mod text_range;

pub(crate) mod cursor;

// Export green tree types.
pub use rowan::Direction;
pub use rowan::GreenNode;
pub use rowan::GreenToken;
pub use rowan::TextRange;
pub use rowan::TextSize;

use crate::diagnostic::Diagnostic;
use crate::syntax_node::SyntaxNode;
use crate::syntax_tree::CmakeScript;

pub fn parse_cmake_text(input: &str) -> (CmakeScript, Vec<Diagnostic>) {
    let (tokens, mut diags) = lexer::tokenize(input);
    let (green_node, mut errors) = parser::parse(&tokens);
    let root = SyntaxNode::new_root(green_node);
    diags.append(&mut errors);
    let cmake_file = CmakeScript::cast(root).unwrap();
    (cmake_file, diags)
}
