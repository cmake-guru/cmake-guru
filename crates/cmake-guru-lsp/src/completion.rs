use crate::lsp::Lsp;

use anyhow::Result;
use line_index::LineCol;
use line_index::LineIndex;
use line_index::TextRange;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::CompletionItem;
use lsp_types::CompletionParams;
use lsp_types::CompletionResponse;
use lsp_types::InsertTextFormat;
use lsp_types::Position;

use cmake_guru_syntax::syntax_node::SyntaxNode;
use cmake_guru_syntax::syntax_node::SyntaxNodeOrToken;
use cmake_guru_syntax::syntax_node::SyntaxToken;
use cmake_guru_syntax::syntax_tree::CmakeArgument;
use cmake_guru_syntax::syntax_tree::CmakeScript;

impl Lsp {
    pub(crate) fn on_completion_request(
        &mut self,
        request: Request,
        connection: &Connection,
    ) -> Result<()> {
        let params = serde_json::from_value::<CompletionParams>(request.params)?;
        let uri = &params.text_document_position.text_document.uri;
        if let Some((cmake_script, line_index)) = self.documents.get(uri) {
            let position = params.text_document_position.position;
            if let Some(completion_items) = on_completion(cmake_script, line_index, position) {
                let result = CompletionResponse::Array(completion_items);
                let response = Response::new_ok(request.id, serde_json::to_value(result)?);
                connection.sender.send(Message::Response(response))?;
            }
        }
        Ok(())
    }
}

fn on_completion(
    cmake_script: &CmakeScript,
    line_index: &LineIndex,
    position: Position,
) -> Option<Vec<CompletionItem>> {
    let line_col = LineCol { line: position.line, col: position.character };
    if let Some(offset) = line_index.offset(line_col) {
        let root = cmake_script.syntax();
        return match root.covering_element(TextRange::new(offset, offset)) {
            SyntaxNodeOrToken::Node(node) => on_node_complete_request(node),
            SyntaxNodeOrToken::Token(token) => on_token_complete_request(token),
        };
    }
    None
}

#[inline]
fn on_node_complete_request(_node: SyntaxNode) -> Option<Vec<CompletionItem>> {
    None
}

#[inline]
#[allow(clippy::collapsible_if)]
fn on_token_complete_request(token: SyntaxToken) -> Option<Vec<CompletionItem>> {
    if let Some(parent) = token.parent() {
        if let Some(argument) = CmakeArgument::cast(parent) {
            return command_argument_completion(&argument);
        }
    }
    None
}

#[inline]
fn command_argument_completion(argument: &CmakeArgument) -> Option<Vec<CompletionItem>> {
    // This is the position of function/macro name and parameters names which we can't provide completions for
    if let Some(command) = argument.command()
        && command.is_function_or_macro()
    {
        return None;
    }
    Some(dolor_sign_argument_completions())
}

#[inline]
fn dolor_sign_argument_completions() -> Vec<CompletionItem> {
    vec![
        CompletionItem {
            label: "${}".into(),
            insert_text: Some("{$0}".into()),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            ..Default::default()
        },
        CompletionItem {
            label: "$ENV".into(),
            insert_text: Some("ENV{$0}".into()),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            ..Default::default()
        },
        CompletionItem {
            label: "$CACHE".into(),
            insert_text: Some("CACHE{$0}".into()),
            insert_text_format: Some(InsertTextFormat::SNIPPET),
            ..Default::default()
        },
    ]
}

#[cfg(test)]
mod tests {

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_complete_argument_with_dolar_sign() {
        let inputs = vec![
            "command($)",
            "command(first $)",
            "command(first second $)",
            "command(first second $ forth)",
        ];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let dolar_sign_pos = input.find('$').unwrap() as u32 + 1;
            let position = Position { line: 0, character: dolar_sign_pos };
            let completion_items = on_completion(&cmake_script, &line_index, position);
            assert!(completion_items.is_some());
            let completions = completion_items.unwrap();
            assert_eq!(completions.len(), 3);
        }
    }

    #[test]
    fn test_complete_first_argument_with_dolar_sign() {
        let inputs = vec!["function($)", "macro($)", "function(foo $)"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let dolar_sign_pos = input.find('$').unwrap() as u32 + 1;
            let position = Position { line: 0, character: dolar_sign_pos };
            let completion_items = on_completion(&cmake_script, &line_index, position);
            assert!(completion_items.is_none());
        }
    }
}
