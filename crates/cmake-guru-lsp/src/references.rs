use crate::lsp::Lsp;

use anyhow::Result;

use line_index::LineCol;
use line_index::LineIndex;
use line_index::TextRange;
use lsp_server::Connection;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::Location;
use lsp_types::Position;
use lsp_types::Range;
use lsp_types::ReferenceParams;
use lsp_types::Uri;

use cmake_guru_syntax::Direction;
use cmake_guru_syntax::syntax_kind::SyntaxKind;
use cmake_guru_syntax::syntax_node::SyntaxNodeOrToken;
use cmake_guru_syntax::syntax_tree::CmakeArgument;
use cmake_guru_syntax::syntax_tree::CmakeCommand;
use cmake_guru_syntax::syntax_tree::CmakeScript;

impl Lsp {
    pub(crate) fn on_references_request(
        &mut self,
        request: Request,
        connection: &Connection,
    ) -> Result<()> {
        let params = serde_json::from_value::<ReferenceParams>(request.params)?;
        let uri = &params.text_document_position.text_document.uri;
        if let Some((cmake_script, line_index)) = self.documents.get(uri) {
            let position = params.text_document_position.position;
            let refs = on_references(uri, cmake_script, line_index, position);
            if !refs.is_empty() {
                let response = Response::new_ok(request.id, refs);
                connection.sender.send(response.into())?;
            }
        }
        Ok(())
    }
}

fn on_references(
    uri: &Uri,
    cmake_script: &CmakeScript,
    line_index: &LineIndex,
    position: Position,
) -> Vec<Location> {
    let line_col = LineCol { line: position.line, col: position.character };
    if let Some(cursor_offset) = line_index.offset(line_col) {
        let root = cmake_script.syntax();
        match root.covering_element(TextRange::new(cursor_offset, cursor_offset)) {
            SyntaxNodeOrToken::Node(_node) => {}
            SyntaxNodeOrToken::Token(token) => {
                if token.kind() != SyntaxKind::IDENT {
                    return vec![];
                }

                let node_or_token = SyntaxNodeOrToken::Token(token.clone());
                return find_references_from_node(uri, &node_or_token, line_index);
            }
        }
    }
    vec![]
}

fn find_references_from_node(
    uri: &Uri,
    node_or_token: &SyntaxNodeOrToken,
    line_index: &LineIndex,
) -> Vec<Location> {
    let mut references: Vec<Location> = vec![];
    if let Some(parent) = node_or_token.parent() {
        if parent.kind() != SyntaxKind::ARGUMENT {
            return references;
        }

        let argument = CmakeArgument::cast(parent).unwrap();
        let command = argument.command().unwrap();
        if !command.is_function_or_macro() || argument.index() != 0 {
            return references;
        }

        let selected_callable_name = node_or_token.to_string();
        for next_command_node in command
            .syntax()
            .siblings(Direction::Next)
            .skip(1)
            .filter(|n| n.kind() == SyntaxKind::COMMAND)
        {
            let next_command = CmakeCommand::cast(next_command_node).unwrap();

            // If the selected command is overrided, ignore next references
            if next_command.is_function_or_macro()
                && let Some(first_arg) = command.first_arg()
                && let Some(next_command_name) = first_arg.name_str()
                && selected_callable_name.eq_ignore_ascii_case(&next_command_name)
            {
                return references;
            }

            let invoke_name = next_command.name_str();
            if invoke_name.eq_ignore_ascii_case(&selected_callable_name.to_string()) {
                let text_range = command.text_range();
                let start = line_index.line_col(text_range.start());
                let end = line_index.line_col(text_range.end());
                let location = Location {
                    uri: uri.clone(),
                    range: Range {
                        start: Position { line: start.line, character: start.col },
                        end: Position { line: end.line, character: end.col },
                    },
                };
                references.push(location);
            }
        }
    }
    references
}

#[cfg(test)]
mod tests {

    use std::str::FromStr;

    use crate::extract_cursor_offset;

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_referencess_on_same_level() {
        let input = "
        function(foo?)
        endfunction()

        FOO()
        foo()
        FoO()
        ";

        let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
        let position = Position { line: 0, character: mark_pos };

        let line_index = LineIndex::new(&new_input);
        let (cmake_script, diags) = parse_cmake_text(&new_input);
        assert_eq!(diags.len(), 0);

        let test_uri: Uri = Uri::from_str("/main.cmake").unwrap();
        let references = on_references(&test_uri, &cmake_script, &line_index, position);
        assert_eq!(references.len(), 3);
    }

    #[test]
    fn test_referencess_on_two_levels() {
        let input = "
        function(foo?)
        endfunction()

        block()
            FOO()
        endblock()

        foreach(i 1 2 3)
            foo()
        endfunction()

        if(true)
            FoO()
        endif()
        ";

        let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
        let position = Position { line: 0, character: mark_pos };

        let line_index = LineIndex::new(&new_input);
        let (cmake_script, diags) = parse_cmake_text(&new_input);
        assert_eq!(diags.len(), 0);

        let test_uri: Uri = Uri::from_str("/main.cmake").unwrap();
        let references = on_references(&test_uri, &cmake_script, &line_index, position);
        assert_eq!(references.len(), 3);
    }

    #[test]
    fn test_referencess_before_overriding_function() {
        let input = "
        function(foo?)
        endfunction()

        FOO()
        foo()

        # Override foo
        function(foo)
        endfunction()
        FoO()
        ";

        let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
        let position = Position { line: 0, character: mark_pos };

        let line_index = LineIndex::new(&new_input);
        let (cmake_script, diags) = parse_cmake_text(&new_input);
        assert_eq!(diags.len(), 0);

        let test_uri: Uri = Uri::from_str("/main.cmake").unwrap();
        let references = on_references(&test_uri, &cmake_script, &line_index, position);
        assert_eq!(references.len(), 2);
    }
}
