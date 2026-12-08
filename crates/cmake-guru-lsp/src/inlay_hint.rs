use crate::lsp::Lsp;

use anyhow::Result;
use line_index::LineIndex;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::InlayHint;
use lsp_types::InlayHintKind;
use lsp_types::InlayHintParams;
use lsp_types::Position;

use cmake_guru_syntax::syntax_tree::CmakeCommand;
use cmake_guru_syntax::syntax_tree::CmakeScript;

impl Lsp {
    pub(crate) fn on_inlay_hint_request(
        &mut self,
        request: Request,
        connection: &Connection,
    ) -> Result<()> {
        let params = serde_json::from_value::<InlayHintParams>(request.params)?;
        let uri = &params.text_document.uri;
        if let Some((cmake_script, line_index)) = self.documents.get(uri) {
            let hints = collect_inlay_hints(cmake_script, line_index);
            if !hints.is_empty() {
                let response = Response::new_ok(request.id, Some(hints));
                connection.sender.send(Message::Response(response))?;
            }
        }
        Ok(())
    }
}

#[inline]
fn collect_inlay_hints(cmake_script: &CmakeScript, line_index: &LineIndex) -> Vec<InlayHint> {
    let mut hints: Vec<InlayHint> = vec![];
    for command in cmake_script.commands() {
        let command_name_lowercase = &command.name_str().to_lowercase();
        let command_name = command_name_lowercase.as_str();
        match command_name {
            "function" | "macro" => callable_inlay_hint(&command, line_index, &mut hints),
            "foreach" => foreach_inlay_hint(&command, line_index, &mut hints),
            "if" | "elseif" | "while" => condition_inlay_hint(&command, line_index, &mut hints),
            _ => {}
        }
    }
    hints
}

#[inline]
fn callable_inlay_hint(command: &CmakeCommand, line_index: &LineIndex, hints: &mut Vec<InlayHint>) {
    // Inlay hint for function/macro name
    if let Some(name) = command.first_arg() {
        let line_col = line_index.line_col(name.text_range().start());
        let hint = InlayHint {
            position: Position { line: line_col.line, character: line_col.col },
            label: "name:".to_string().into(),
            kind: Some(InlayHintKind::PARAMETER),
            padding_left: None,
            padding_right: Some(true),
            tooltip: Some("Callable name".to_string().into()),
            text_edits: None,
            data: None,
        };
        hints.push(hint);
    }

    // Inlay hint for function/macro arguments
    if let Some(first_def_arg) = command.args().nth(1) {
        let line_col = line_index.line_col(first_def_arg.text_range().start());
        let hint = InlayHint {
            position: Position { line: line_col.line, character: line_col.col },
            label: "args:".to_string().into(),
            kind: Some(InlayHintKind::PARAMETER),
            padding_left: None,
            padding_right: Some(true),
            tooltip: Some("Callable arguments".to_string().into()),
            text_edits: None,
            data: None,
        };
        hints.push(hint);
    }
}

#[inline]
fn foreach_inlay_hint(command: &CmakeCommand, line_index: &LineIndex, hints: &mut Vec<InlayHint>) {
    // Inlay hint for foreach variable name
    if let Some(name) = command.first_arg() {
        let line_col = line_index.line_col(name.text_range().start());
        let hint = InlayHint {
            position: Position { line: line_col.line, character: line_col.col },
            label: "loop_var:".to_string().into(),
            kind: Some(InlayHintKind::PARAMETER),
            padding_left: None,
            padding_right: Some(true),
            tooltip: Some("Loop variable".to_string().into()),
            text_edits: None,
            data: None,
        };
        hints.push(hint);
    }
}

#[inline]
fn condition_inlay_hint(
    command: &CmakeCommand,
    line_index: &LineIndex,
    hints: &mut Vec<InlayHint>,
) {
    // Inlay hint for if/while condition
    if let Some(name) = command.first_arg() {
        let line_col = line_index.line_col(name.text_range().start());
        let hint = InlayHint {
            position: Position { line: line_col.line, character: line_col.col },
            label: "condition:".to_string().into(),
            kind: Some(InlayHintKind::PARAMETER),
            padding_left: None,
            padding_right: Some(true),
            tooltip: Some("Control flow condition".to_string().into()),
            text_edits: None,
            data: None,
        };
        hints.push(hint);
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_inlay_hint_for_callable_name() {
        let inputs = vec!["function(foo)"];
        for input in inputs {
            let line_index = LineIndex::new(&input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let hints = collect_inlay_hints(&cmake_script, &line_index);
            assert_eq!(hints.len(), 1);
            assert_eq!(hints[0].kind, Some(InlayHintKind::PARAMETER));
        }
    }

    #[test]
    fn test_inlay_hint_for_callable_name_and_args() {
        let inputs = vec!["function(foo a)", "function(foo a b)"];
        for input in inputs {
            let line_index = LineIndex::new(&input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let hints = collect_inlay_hints(&cmake_script, &line_index);
            assert_eq!(hints.len(), 2);
            assert_eq!(hints[0].kind, Some(InlayHintKind::PARAMETER))
        }
    }

    #[test]
    fn test_inlay_hint_for_foreech_loop_var() {
        let inputs = vec!["foreach(i IN ITEMS list)"];
        for input in inputs {
            let line_index = LineIndex::new(&input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let hints = collect_inlay_hints(&cmake_script, &line_index);
            assert_eq!(hints.len(), 1);
            assert_eq!(hints[0].kind, Some(InlayHintKind::PARAMETER))
        }
    }

    #[test]
    fn test_inlay_hint_for_condition() {
        let inputs = vec!["if(True)", "elseif(True)", "while(condition)"];
        for input in inputs {
            let line_index = LineIndex::new(&input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let hints = collect_inlay_hints(&cmake_script, &line_index);
            assert_eq!(hints.len(), 1);
            assert_eq!(hints[0].kind, Some(InlayHintKind::PARAMETER))
        }
    }
}
