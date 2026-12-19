use crate::lsp::Lsp;

use anyhow::Result;
use line_index::LineCol;
use line_index::LineIndex;
use lsp_server::Connection;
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
                connection.sender.send(response.into())?;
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
        hints.push(create_inlay_hint_right_padding("name:", "Callable name", line_col));
    }

    // Inlay hint for function/macro arguments
    if let Some(first_def_arg) = command.args().nth(1) {
        let line_col = line_index.line_col(first_def_arg.text_range().start());
        hints.push(create_inlay_hint_right_padding("args:", "Callable arguments", line_col));
    }
}

#[inline]
fn foreach_inlay_hint(command: &CmakeCommand, line_index: &LineIndex, hints: &mut Vec<InlayHint>) {
    let foreach_argc = command.args_count();
    if foreach_argc == 0 {
        return;
    }

    // Inlay hint for foreach variable name
    if let Some(name) = command.first_arg() {
        let line_col = line_index.line_col(name.text_range().start());
        hints.push(create_inlay_hint_right_padding("loop_var:", "Loop variable", line_col));
    }

    let command_text = command.text();
    let is_modern_foreach = command_text.contains("IN") || command_text.contains("RANGE");

    // Legacy foreach -> foreach(<var> <items>)
    if !is_modern_foreach {
        let items_count = foreach_argc - 1;
        // Legacy foreach -> foreach(<var>) without items
        if items_count == 0 {
            let loop_var = command.first_arg().unwrap();
            let line_col = line_index.line_col(loop_var.text_range().end());
            hints.push(create_inlay_hint_left_padding("in []", "Loop over empty items", line_col));
            return;
        }

        let loop_var = command.first_arg().unwrap();
        let line_col = line_index.line_col(loop_var.text_range().end());
        hints.push(create_inlay_hint_left_padding("in [", "Loop items start", line_col));

        let last_items = command.args().last().unwrap();
        let line_col = line_index.line_col(last_items.text_range().end());
        hints.push(create_inlay_hint_right_padding(" ]", "Loop items end", line_col));
        return;
    }

    if let Some(second_arg) = command.args().nth(1) {
        let second_arg_text = second_arg.text();
        if second_arg_text == "RANGE" {
            let range_argc = foreach_argc - 2;
            if range_argc == 0 || range_argc > 3 {
                return;
            }

            // Range arguments can be one of the following
            // argc=1 -> RANGE <stop>
            // argc=2 -> RANGE <start> <stop>
            // argc=3 -> RANGE <start> <stop> <step>
            if range_argc == 1 {
                let start = command.args().nth(2).unwrap();
                let line_col = line_index.line_col(start.text_range().start());
                hints.push(create_inlay_hint_right_padding("0..<=", "Range stop", line_col));
                return;
            }

            let start = command.args().nth(2).unwrap();
            let line_col = line_index.line_col(start.text_range().start());
            hints.push(create_inlay_hint_right_padding("start:", "Range start", line_col));

            let stop = command.args().nth(3).unwrap();
            let line_col = line_index.line_col(stop.text_range().start());
            hints.push(create_inlay_hint_right_padding("stop:", "Range stop", line_col));

            if range_argc == 3 {
                let step = command.args().nth(4).unwrap();
                let line_col = line_index.line_col(step.text_range().start());
                hints.push(create_inlay_hint_right_padding("step:", "Range step", line_col));
            }
        }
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
        hints.push(create_inlay_hint_right_padding(
            "Condition:",
            "Control flow condition",
            line_col,
        ));
    }
}

#[inline]
fn create_inlay_hint_right_padding(
    label: impl Into<String>,
    tooltip: impl Into<String>,
    line_col: LineCol,
) -> InlayHint {
    InlayHint {
        position: Position { line: line_col.line, character: line_col.col },
        label: label.into().into(),
        kind: Some(InlayHintKind::PARAMETER),
        padding_left: None,
        padding_right: Some(true),
        tooltip: Some(tooltip.into().into()),
        text_edits: None,
        data: None,
    }
}

#[inline]
fn create_inlay_hint_left_padding(
    label: impl Into<String>,
    tooltip: impl Into<String>,
    line_col: LineCol,
) -> InlayHint {
    InlayHint {
        position: Position { line: line_col.line, character: line_col.col },
        label: label.into().into(),
        kind: Some(InlayHintKind::PARAMETER),
        padding_left: Some(true),
        padding_right: None,
        tooltip: Some(tooltip.into().into()),
        text_edits: None,
        data: None,
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;
    use pretty_assertions::assert_str_eq;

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
    fn test_inlay_hint_legacy_foreech_empty_items() {
        let inputs = vec!["foreach(i)"];
        for input in inputs {
            let line_index = LineIndex::new(&input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);

            let hints = collect_inlay_hints(&cmake_script, &line_index);
            assert_eq!(hints.len(), 2);

            let loop_var_hint = &hints[0];
            assert_eq!(loop_var_hint.kind, Some(InlayHintKind::PARAMETER));
            let hint_label: String = format!("{:?}", loop_var_hint.label);
            assert_str_eq!(hint_label, "String(\"loop_var:\")");

            let empty_items = &hints[1];
            assert_eq!(empty_items.kind, Some(InlayHintKind::PARAMETER));
            let hint_label: String = format!("{:?}", empty_items.label);
            assert_str_eq!(hint_label, "String(\"in []\")");
        }
    }

    #[test]
    fn test_inlay_hint_legacy_foreech_items() {
        let inputs = vec!["foreach(i 1 2 3 4)"];
        for input in inputs {
            let line_index = LineIndex::new(&input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);

            let hints = collect_inlay_hints(&cmake_script, &line_index);
            assert_eq!(hints.len(), 3);

            let loop_var_hint = &hints[0];
            assert_eq!(loop_var_hint.kind, Some(InlayHintKind::PARAMETER));
            let hint_label: String = format!("{:?}", loop_var_hint.label);
            assert_str_eq!(hint_label, "String(\"loop_var:\")");

            let hint_start = &hints[1];
            let hint_label: String = format!("{:?}", hint_start.label);
            assert_str_eq!(hint_label, "String(\"in [\")");

            let hint_end = &hints[2];
            let hint_label: String = format!("{:?}", hint_end.label);
            assert_str_eq!(hint_label, "String(\" ]\")");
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
            let loop_var_hint = &hints[0];
            assert_eq!(loop_var_hint.kind, Some(InlayHintKind::PARAMETER));
            let hint_label: String = format!("{:?}", loop_var_hint.label);
            assert_str_eq!(hint_label, "String(\"loop_var:\")");
        }
    }

    #[test]
    fn test_inlay_hint_for_foreech_range_stop() {
        let input = "foreach(i RANGE 10)";
        let line_index = LineIndex::new(&input);
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);

        // Expected: foreach(loop_var: i RANGE 0..<=10)
        let hints = collect_inlay_hints(&cmake_script, &line_index);
        assert_eq!(hints.len(), 2);

        let loop_var_hint = &hints[0];
        assert_eq!(loop_var_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", loop_var_hint.label);
        assert_str_eq!(hint_label, "String(\"loop_var:\")");

        let range_stop_hint = &hints[1];
        assert_eq!(range_stop_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", range_stop_hint.label);
        assert_str_eq!(hint_label, "String(\"0..<=\")");
    }

    #[test]
    fn test_inlay_hint_for_foreech_range_start_stop() {
        let input = "foreach(i RANGE 1 10)";
        let line_index = LineIndex::new(&input);
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);

        // Expected: foreach(loop_var: i RANGE start:1 stop:10)
        let hints = collect_inlay_hints(&cmake_script, &line_index);
        assert_eq!(hints.len(), 3);

        let loop_var_hint = &hints[0];
        assert_eq!(loop_var_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", loop_var_hint.label);
        assert_str_eq!(hint_label, "String(\"loop_var:\")");

        let range_start_hint = &hints[1];
        assert_eq!(range_start_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", range_start_hint.label);
        assert_str_eq!(hint_label, "String(\"start:\")");

        let range_stop_hint = &hints[2];
        assert_eq!(range_stop_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", range_stop_hint.label);
        assert_str_eq!(hint_label, "String(\"stop:\")");
    }

    #[test]
    fn test_inlay_hint_for_foreech_range_start_stop_step() {
        let input = "foreach(i RANGE 1 10 2)";
        let line_index = LineIndex::new(&input);
        let (cmake_script, diags) = parse_cmake_text(&input);
        assert_eq!(diags.len(), 0);

        // Expected: foreach(loop_var: i RANGE start:1 stop:10 step:2)
        let hints = collect_inlay_hints(&cmake_script, &line_index);
        assert_eq!(hints.len(), 4);

        let loop_var_hint = &hints[0];
        assert_eq!(loop_var_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", loop_var_hint.label);
        assert_str_eq!(hint_label, "String(\"loop_var:\")");

        let range_start_hint = &hints[1];
        assert_eq!(range_start_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", range_start_hint.label);
        assert_str_eq!(hint_label, "String(\"start:\")");

        let range_stop_hint = &hints[2];
        assert_eq!(range_stop_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", range_stop_hint.label);
        assert_str_eq!(hint_label, "String(\"stop:\")");

        let range_step_hint = &hints[3];
        assert_eq!(range_step_hint.kind, Some(InlayHintKind::PARAMETER));
        let hint_label: String = format!("{:?}", range_step_hint.label);
        assert_str_eq!(hint_label, "String(\"step:\")");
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
