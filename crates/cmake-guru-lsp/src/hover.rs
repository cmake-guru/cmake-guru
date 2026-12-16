use crate::builtin::CMAKE_BUILTIN_COMMANDS;
use crate::builtin::CMAKE_BUILTIN_MODULES;
use crate::builtin::CMAKE_BUILTIN_POLICIES;
use crate::builtin::CMAKE_BUILTIN_VARIABLES;
use crate::builtin::CmakeDocument;
use crate::lsp::Lsp;

use anyhow::Result;

use line_index::LineCol;
use line_index::LineIndex;
use line_index::TextRange;
use lsp_server::Connection;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::Hover;
use lsp_types::HoverContents;
use lsp_types::HoverParams;
use lsp_types::MarkupContent;
use lsp_types::MarkupKind;
use lsp_types::Position;

use cmake_guru_syntax::syntax_kind::SyntaxKind;
use cmake_guru_syntax::syntax_node::SyntaxNode;
use cmake_guru_syntax::syntax_node::SyntaxNodeOrToken;
use cmake_guru_syntax::syntax_node::SyntaxToken;
use cmake_guru_syntax::syntax_tree::CmakeScript;

impl Lsp {
    pub(crate) fn on_hover_request(
        &mut self,
        request: Request,
        connection: &Connection,
    ) -> Result<()> {
        let params = serde_json::from_value::<HoverParams>(request.params)?;
        let uri = &params.text_document_position_params.text_document.uri;
        if let Some((cmake_script, line_index)) = self.documents.get(uri) {
            let position = params.text_document_position_params.position;
            if let Some(hover) = on_hover(cmake_script, line_index, position) {
                let response = Response::new_ok(request.id, Some(hover));
                connection.sender.send(response.into())?;
            }
        }
        Ok(())
    }
}

fn on_hover(
    cmake_script: &CmakeScript,
    line_index: &LineIndex,
    position: Position,
) -> Option<Hover> {
    let line_col = LineCol { line: position.line, col: position.character };
    if let Some(cursor_offset) = line_index.offset(line_col) {
        let root = cmake_script.syntax();
        return match root.covering_element(TextRange::new(cursor_offset, cursor_offset)) {
            SyntaxNodeOrToken::Node(node) => on_node_hover_request(node),
            SyntaxNodeOrToken::Token(token) => on_token_hover_request(token),
        };
    }
    None
}

#[inline]
fn on_node_hover_request(_node: SyntaxNode) -> Option<Hover> {
    None
}

#[inline]
#[allow(clippy::collapsible_if)]
fn on_token_hover_request(token: SyntaxToken) -> Option<Hover> {
    if token.parent().is_none() || token.kind() != SyntaxKind::IDENT {
        return None;
    }

    let token_str = token.text();
    let parent = token.parent().unwrap();

    // Hover for builtin command
    let is_command = parent.kind() == SyntaxKind::COMMAND;
    if is_command {
        return CMAKE_BUILTIN_COMMANDS.get(token_str).map(make_markdown_hover);
    }

    // Hover for builtin variable, module or poilcy
    let is_argument = parent.kind() == SyntaxKind::ARGUMENT;
    if is_argument {
        // Cmake Policy hover
        if token_str.starts_with("CMP") {
            return CMAKE_BUILTIN_POLICIES.get(&token_str.to_lowercase()).map(make_markdown_hover);
        }

        // Cmake variable hover
        if let Some(description) = CMAKE_BUILTIN_VARIABLES.get(&token_str.to_lowercase()) {
            return Some(make_markdown_hover(description));
        }

        // Cmake module hover
        if let Some(description) = CMAKE_BUILTIN_MODULES.get(&token_str.to_lowercase()) {
            return Some(make_markdown_hover(description));
        }
    }

    None
}

#[inline]
fn make_markdown_hover(expected: &CmakeDocument) -> Hover {
    let kind = MarkupKind::Markdown;
    let contents =
        HoverContents::Markup(MarkupContent { kind, value: expected.documents().into() });
    Hover { contents, range: None }
}

#[cfg(test)]
mod tests {

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

    use crate::extract_cursor_offset;

    #[test]
    fn test_hover_cmake_builtin_modules() {
        let inputs = vec!["include(Android?TestUtilities)"];

        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let hover_result = on_hover(&cmake_script, &line_index, position);
            assert!(hover_result.is_some());
            let hover = hover_result.unwrap();
            let expected = CmakeDocument::new(
                "AndroidTestUtilities",
                "Create a test that automatically loads specified data onto an Android device",
            );
            assert_eq!(hover, make_markdown_hover(&expected))
        }
    }

    #[test]
    fn test_hover_cmake_builtin_commands() {
        let inputs = vec!["cmake_?policy(SET CMP0180 NEW)"];

        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let hover_result = on_hover(&cmake_script, &line_index, position);
            assert!(hover_result.is_some());
            let hover = hover_result.unwrap();
            let expected = CmakeDocument::new("cmake_policy", "Manage CMake Policy settings");
            assert_eq!(hover, make_markdown_hover(&expected))
        }
    }

    #[test]
    fn test_hover_cmake_builtin_variables() {
        let inputs = vec!["command(CMAKE_CURRENT?_FUNCTION)"];

        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let hover_result = on_hover(&cmake_script, &line_index, position);
            assert!(hover_result.is_some());
            let hover = hover_result.unwrap();
            let expected = CmakeDocument::new(
                "CMAKE_CURRENT_FUNCTION",
                "holds the name of the currently executing function",
            );
            assert_eq!(hover, make_markdown_hover(&expected))
        }
    }

    #[test]
    fn test_hover_cmake_builtin_policies() {
        let inputs = vec!["cmake_policy(SET CMP?0180 NEW)"];

        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let hover_result = on_hover(&cmake_script, &line_index, position);
            assert!(hover_result.is_some());
            let hover = hover_result.unwrap();
            let expected = CmakeDocument::new(
                "CMP0180",
                "``project()`` always sets ``<PROJECT-NAME>_*`` as normal variables",
            );
            assert_eq!(hover, make_markdown_hover(&expected))
        }
    }
}
