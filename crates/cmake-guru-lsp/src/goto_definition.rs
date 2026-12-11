use crate::lsp::Lsp;

use anyhow::Result;

use line_index::LineCol;
use line_index::LineIndex;
use line_index::TextRange;
use lsp_server::Connection;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::GotoDefinitionParams;
use lsp_types::GotoDefinitionResponse;
use lsp_types::Location;
use lsp_types::Position;
use lsp_types::Range;
use lsp_types::Uri;

use cmake_guru_syntax::Direction;
use cmake_guru_syntax::syntax_kind::SyntaxKind;
use cmake_guru_syntax::syntax_node::SyntaxNode;
use cmake_guru_syntax::syntax_node::SyntaxNodeOrToken;
use cmake_guru_syntax::syntax_tree::CmakeCommand;
use cmake_guru_syntax::syntax_tree::CmakeScript;

impl Lsp {
    pub(crate) fn on_go_to_definition_request(
        &mut self,
        request: Request,
        connection: &Connection,
    ) -> Result<()> {
        let params = serde_json::from_value::<GotoDefinitionParams>(request.params)?;
        let uri = &params.text_document_position_params.text_document.uri;
        if let Some((cmake_script, line_index)) = self.documents.get(uri) {
            let position = params.text_document_position_params.position;
            if let Some(definition_location) =
                on_go_to_definition(uri, cmake_script, line_index, position)
            {
                let definition_response = GotoDefinitionResponse::Scalar(definition_location);
                let response = Response::new_ok(request.id, definition_response);
                connection.sender.send(response.into())?;
            }
        }

        Ok(())
    }
}

fn on_go_to_definition(
    uri: &Uri,
    cmake_script: &CmakeScript,
    line_index: &LineIndex,
    position: Position,
) -> Option<Location> {
    let line_col = LineCol { line: position.line, col: position.character };
    if let Some(cursor_offset) = line_index.offset(line_col) {
        let root = cmake_script.syntax();
        match root.covering_element(TextRange::new(cursor_offset, cursor_offset)) {
            SyntaxNodeOrToken::Node(_node) => {}
            SyntaxNodeOrToken::Token(token) => {
                if token.kind() != SyntaxKind::IDENT {
                    return None;
                }

                let node_or_token = SyntaxNodeOrToken::Token(token.clone());
                if let Some(location) =
                    find_definition_from_node(uri, &node_or_token, token.parent(), line_index)
                {
                    return Some(location);
                }
            }
        }
    }
    None
}

fn find_definition_from_node(
    uri: &Uri,
    node_or_token: &SyntaxNodeOrToken,
    parent: Option<SyntaxNode>,
    line_index: &LineIndex,
) -> Option<Location> {
    if let Some(parent) = parent {
        if parent.kind() != SyntaxKind::COMMAND {
            return None;
        }

        for sibling in parent.siblings(Direction::Prev).filter(|n| n.kind() == SyntaxKind::COMMAND)
        {
            if is_callable_with_name(&node_or_token.to_string(), sibling.clone()) {
                let text_range = sibling.text_range();
                let start = line_index.line_col(text_range.start());
                let end = line_index.line_col(text_range.end());
                let location = Location {
                    uri: uri.clone(),
                    range: Range {
                        start: Position { line: start.line, character: start.col },
                        end: Position { line: end.line, character: end.col },
                    },
                };
                return Some(location);
            }
        }
    }
    None
}

fn is_callable_with_name(name: &str, node: SyntaxNode) -> bool {
    if let Some(command) = CmakeCommand::cast(node) {
        if !command.is_function_or_macro() {
            return false;
        }

        if let Some(first_argument) = command.first_arg() {
            let callable_name = first_argument.name_str().unwrap();
            return name.eq_ignore_ascii_case(&callable_name);
        }
    }
    false
}

#[cfg(test)]
mod tests {

    use std::str::FromStr;

    use crate::extract_cursor_offset;

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_definition_on_same_level() {
        let inputs = vec![
            "
            function(foo)
            endfunction()

            foo?()
            ",
            "
            function(foo)
            endfunction()

            FOO?()
            ",
            "
            function(FOO)
            endfunction()

            foo?()
            ",
        ];

        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);

            let test_uri: Uri = Uri::from_str("/main.cmake").unwrap();
            let result = on_go_to_definition(&test_uri, &cmake_script, &line_index, position);
            assert!(result.is_some());
            let definition = result.unwrap();
            let loc_start = definition.range.start;
            assert_eq!(loc_start.line, 1);
            assert_eq!(loc_start.character, 12);
        }
    }

    #[test]
    fn test_definition_on_sibling() {
        let input = "
        function(foo)
        endfunction()

        function(foo2)
            # Should jump to this
            function(foo)
            endfunction()

            foo?()
        endfunction()
        ";

        let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
        let position = Position { line: 0, character: mark_pos };

        let line_index = LineIndex::new(&new_input);
        let (cmake_script, diags) = parse_cmake_text(&new_input);
        assert_eq!(diags.len(), 0);

        let test_uri: Uri = Uri::from_str("/main.cmake").unwrap();
        let result = on_go_to_definition(&test_uri, &cmake_script, &line_index, position);
        assert!(result.is_some());
        let definition = result.unwrap();
        let loc_start = definition.range.start;
        assert_eq!(loc_start.line, 6);
        assert_eq!(loc_start.character, 12);
    }

    #[test]
    fn test_definition_on_same_parent_level() {
        let input = "
        function(foo)
        endfunction()

        function(foo2)
            foo?()
        endfunction()
        ";

        let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
        let position = Position { line: 0, character: mark_pos };

        let line_index = LineIndex::new(&new_input);
        let (cmake_script, diags) = parse_cmake_text(&new_input);
        assert_eq!(diags.len(), 0);

        let test_uri: Uri = Uri::from_str("/main.cmake").unwrap();
        let result = on_go_to_definition(&test_uri, &cmake_script, &line_index, position);
        assert!(result.is_some());
        let definition = result.unwrap();
        let loc_start = definition.range.start;
        assert_eq!(loc_start.line, 1);
        assert_eq!(loc_start.character, 8);
    }

    #[test]
    fn test_invalid_definition_on_same_parent_level() {
        let input = "
        function(foo)
        endfunction()

        function(foo2 foo?)
        endfunction()
        ";

        let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
        let position = Position { line: 0, character: mark_pos };

        let line_index = LineIndex::new(&new_input);
        let (cmake_script, diags) = parse_cmake_text(&new_input);
        assert_eq!(diags.len(), 0);

        let test_uri: Uri = Uri::from_str("/main.cmake").unwrap();
        let result = on_go_to_definition(&test_uri, &cmake_script, &line_index, position);
        assert!(result.is_none());
    }
}
