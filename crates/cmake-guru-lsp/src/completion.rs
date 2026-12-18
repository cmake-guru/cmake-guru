use crate::builtin::CMAKE_BUILTIN_COMMANDS;
use crate::builtin::CMAKE_BUILTIN_MODULES;
use crate::builtin::CMAKE_BUILTIN_POLICIES;
use crate::builtin::CMAKE_BUILTIN_VARIABLES;
use crate::builtin::CmakeDocument;
use crate::lsp::Lsp;

use std::collections::HashMap;
use std::sync::LazyLock;

use anyhow::Result;
use line_index::LineCol;
use line_index::LineIndex;
use line_index::TextRange;
use line_index::TextSize;
use lsp_server::Connection;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::CompletionItem;
use lsp_types::CompletionItemKind;
use lsp_types::CompletionParams;
use lsp_types::CompletionResponse;
use lsp_types::Documentation;
use lsp_types::InsertTextFormat;
use lsp_types::MarkupContent;
use lsp_types::MarkupKind;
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
                let response = Response::new_ok(request.id, result);
                connection.sender.send(response.into())?;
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
    if let Some(cursor_offset) = line_index.offset(line_col) {
        let root = cmake_script.syntax();
        return match root.covering_element(TextRange::new(cursor_offset, cursor_offset)) {
            SyntaxNodeOrToken::Node(node) => on_node_complete_request(node, cursor_offset),
            SyntaxNodeOrToken::Token(token) => on_token_complete_request(token, cursor_offset),
        };
    }
    None
}

#[inline]
fn on_node_complete_request(
    _node: SyntaxNode,
    _cursor_offset: TextSize,
) -> Option<Vec<CompletionItem>> {
    None
}

#[inline]
fn on_token_complete_request(
    token: SyntaxToken,
    cursor_offset: TextSize,
) -> Option<Vec<CompletionItem>> {
    if let Some(parent) = token.parent() {
        if let Some(argument) = CmakeArgument::cast(parent) {
            return command_argument_completion(&argument, cursor_offset);
        }
        return command_completion(&token, cursor_offset);
    }
    None
}

#[inline]
fn command_completion(token: &SyntaxToken, cursor_offset: TextSize) -> Option<Vec<CompletionItem>> {
    if cursor_offset < token.text_range().start() {
        return None;
    }
    let cursor_idx: usize = (cursor_offset - token.text_range().start()).into();
    let cursor_prefix = token.text()[..cursor_idx].to_string();
    Some(cmake_builtin_command_completions(&cursor_prefix))
}

#[inline]
fn command_argument_completion(
    argument: &CmakeArgument,
    cursor_offset: TextSize,
) -> Option<Vec<CompletionItem>> {
    // This is the position of function/macro name and parameters names which we can't provide completions for
    if let Some(command) = argument.command()
        && command.is_function_or_macro()
    {
        return None;
    }

    if cursor_offset < argument.text_range().start() {
        return None;
    }

    let cursor_idx: usize = (cursor_offset - argument.text_range().start()).into();
    let cursor_prefix = argument.text()[..cursor_idx].to_string();

    // Auto complete for ${<variables>}
    if cursor_prefix.contains("${")
        && !cursor_prefix.ends_with("$")
        && let Some(variable_prefix) = cursor_prefix.split("${").last()
    {
        let variables =
            cmake_builtin_collection_completions(variable_prefix, &CMAKE_BUILTIN_VARIABLES);
        return Some(variables);
    }

    // Auto complete to ${}, $ENV{}, $CACHE{}
    if cursor_prefix.ends_with("$") {
        return Some(dolor_sign_argument_completions());
    }

    // Auto complete for policies
    if cursor_prefix.starts_with("CMP") {
        return Some(cmake_builtin_collection_completions(&cursor_prefix, &CMAKE_BUILTIN_POLICIES));
    }

    let variables = cmake_builtin_collection_completions(&cursor_prefix, &CMAKE_BUILTIN_VARIABLES);
    let modules = cmake_builtin_collection_completions(&cursor_prefix, &CMAKE_BUILTIN_MODULES);
    if variables.is_empty() && modules.is_empty() {
        return None;
    }

    let mut complestions = Vec::with_capacity(variables.len() + modules.len());
    complestions.extend(variables);
    complestions.extend(modules);
    Some(complestions)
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

#[inline]
fn cmake_builtin_command_completions(prefix: &str) -> Vec<CompletionItem> {
    let prefix_lower = prefix.to_lowercase();
    let mut complestions: Vec<CompletionItem> = vec![];
    for (label, document) in CMAKE_BUILTIN_COMMANDS.iter() {
        if label.starts_with(&prefix_lower) {
            let completion = CompletionItem {
                label: document.label().to_string(),
                kind: Some(CompletionItemKind::FUNCTION),
                insert_text: Some(format!("{}($0)", document.label()).to_string()),
                insert_text_format: Some(InsertTextFormat::SNIPPET),
                documentation: Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: document.documents().into(),
                })),
                ..Default::default()
            };
            complestions.push(completion);
        }
    }
    complestions
}

#[inline]
fn cmake_builtin_collection_completions(
    prefix: &str,
    collection: &LazyLock<HashMap<String, CmakeDocument>>,
) -> Vec<CompletionItem> {
    let prefix_lower = prefix.to_lowercase();
    let mut complestions: Vec<CompletionItem> = vec![];
    for (label, document) in collection.iter() {
        if label.starts_with(&prefix_lower) {
            let completion = CompletionItem {
                label: document.label().to_string(),
                kind: Some(CompletionItemKind::VARIABLE),
                insert_text: Some(document.label().to_string()),
                insert_text_format: Some(InsertTextFormat::PLAIN_TEXT),
                documentation: Some(Documentation::MarkupContent(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: document.documents().into(),
                })),
                ..Default::default()
            };
            complestions.push(completion);
        }
    }
    complestions
}

#[cfg(test)]
mod tests {

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

    use crate::extract_cursor_offset;

    #[test]
    fn test_complete_variable_dereference() {
        let inputs = vec![
            "command(${?})",
            "command(first ${?)",
            "command(first second ${?)",
            "command(first second ${? forth)",
            "command(first second ${DEST_DIR}/${?)",
            "set(outdir \"${DEST_DIR}${?\")",
            "set(outdir /path_1/${?/path_2)",
            "command(${CMAKE_?})",
            "command(\"${CMAKE_?}\")",
            "command(\"${CMAKE_CURRENT?}\")",
            "command(\"${CMAKE_CURRENT_?}\")",
        ];

        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let completion_items = on_completion(&cmake_script, &line_index, position);
            assert!(completion_items.is_some());
            let completion_items = completion_items.unwrap();
            assert_eq!(completion_items.len(), 1);
            assert_str_eq!(completion_items[0].label, "CMAKE_CURRENT_FUNCTION");
        }
    }

    #[test]
    fn test_complete_argument_with_dolar_sign() {
        let inputs = vec![
            "command($?)",
            "command(first $?)",
            "command(first second $?)",
            "command(first second $? forth)",
            "command(first second ${DEST_DIR}/$?)",
            "set(outdir \"${DEST_DIR}$?\")",
            "set(outdir /path_1/$?/path_2)",
        ];
        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let completion_items = on_completion(&cmake_script, &line_index, position);
            assert!(completion_items.is_some());
            let completions = completion_items.unwrap();
            assert_eq!(completions.len(), 3);
        }
    }

    #[test]
    fn test_complete_command() {
        let inputs = vec!["cmake_pol?"];
        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, _) = parse_cmake_text(&new_input);
            let completion_result = on_completion(&cmake_script, &line_index, position);
            assert!(completion_result.is_some());
            let completion_items = completion_result.unwrap();
            assert_str_eq!(completion_items[0].label, "cmake_policy");
        }
    }

    #[test]
    fn test_complete_policy() {
        let inputs = vec!["cmake_policy(CMP01?)", "cmake_policy(SET CMP0? NEW)"];
        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let completion_result = on_completion(&cmake_script, &line_index, position);
            assert!(completion_result.is_some());
            let completion_items = completion_result.unwrap();
            assert_str_eq!(completion_items[0].label, "CMP0180");
        }
    }

    #[test]
    fn test_complete_variables() {
        let inputs = vec!["message(STATUS CMAKE_CURRENT_F?)"];
        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let completion_result = on_completion(&cmake_script, &line_index, position);
            assert!(completion_result.is_some());
            let completion_items = completion_result.unwrap();
            assert_str_eq!(completion_items[0].label, "CMAKE_CURRENT_FUNCTION");
        }
    }

    #[test]
    fn test_complete_modules() {
        let inputs = vec!["include(Android?)"];
        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let completion_result = on_completion(&cmake_script, &line_index, position);
            assert!(completion_result.is_some());
            let completion_items = completion_result.unwrap();
            assert_str_eq!(completion_items[0].label, "AndroidTestUtilities");
        }
    }

    #[test]
    fn test_complete_first_argument_with_dolar_sign() {
        let inputs = vec!["function($?)", "macro($?)", "function(foo $?)"];
        for input in inputs {
            let (new_input, mark_pos) = extract_cursor_offset(input).unwrap();
            let position = Position { line: 0, character: mark_pos };

            let line_index = LineIndex::new(&new_input);
            let (cmake_script, diags) = parse_cmake_text(&new_input);
            assert_eq!(diags.len(), 0);
            let completion_items = on_completion(&cmake_script, &line_index, position);
            assert!(completion_items.is_none());
        }
    }
}
