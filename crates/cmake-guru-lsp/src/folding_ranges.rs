use crate::lsp::Lsp;

use anyhow::Result;
use line_index::LineCol;
use line_index::LineIndex;
use line_index::TextRange;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::FoldingRange;
use lsp_types::FoldingRangeKind;
use lsp_types::FoldingRangeParams;

use cmake_guru_syntax::syntax_kind::SyntaxKind;
use cmake_guru_syntax::syntax_tree::CmakeScript;

impl Lsp {
    pub(crate) fn on_folding_range_request(
        &mut self,
        request: Request,
        connection: &Connection,
    ) -> Result<()> {
        let params = serde_json::from_value::<FoldingRangeParams>(request.params)?;
        let uri = &params.text_document.uri;
        let path = &uri.path().to_string();
        if let Some((cmake_script, line_index)) = self.documents.get(path) {
            let folding_ranges = collect_folding_ranges(cmake_script, line_index);
            let response = Response::new_ok(request.id, folding_ranges);
            connection.sender.send(Message::Response(response))?;
        }
        Ok(())
    }
}

fn collect_folding_ranges(cmake_script: &CmakeScript, line_index: &LineIndex) -> Vec<FoldingRange> {
    let mut folding = vec![];

    let mut function_locs: Vec<TextRange> = vec![];
    let mut macro_locs: Vec<TextRange> = vec![];
    let mut block_locs: Vec<TextRange> = vec![];
    let mut while_locs: Vec<TextRange> = vec![];
    let mut for_each_locs: Vec<TextRange> = vec![];
    let mut if_locs: Vec<TextRange> = vec![];

    for command in cmake_script.commands() {
        let command_name = command.name_str();
        match command_name.as_str() {
            "function" => function_locs.push(command.text_range()),
            "macro" => macro_locs.push(command.text_range()),
            "block" => block_locs.push(command.text_range()),
            "while" => while_locs.push(command.text_range()),
            "foreach" => for_each_locs.push(command.text_range()),
            "if" => if_locs.push(command.text_range()),

            "endfunction" => {
                if let Some(start_loc) = function_locs.pop() {
                    let start_line_col = line_index.line_col(start_loc.start());
                    let end_line_col = line_index.line_col(command.text_range().end());
                    let kind = Some(FoldingRangeKind::Region);
                    let collapsed_text = Some("function (...)".to_string());
                    let folding_range =
                        make_folding_range(start_line_col, end_line_col, kind, collapsed_text);
                    folding.push(folding_range);
                }
            }
            "endmacro" => {
                if let Some(start_loc) = macro_locs.pop() {
                    let start_line_col = line_index.line_col(start_loc.start());
                    let end_line_col = line_index.line_col(command.text_range().end());
                    let kind = Some(FoldingRangeKind::Region);
                    let collapsed_text = Some("macro (...)".to_string());
                    let folding_range =
                        make_folding_range(start_line_col, end_line_col, kind, collapsed_text);
                    folding.push(folding_range);
                }
            }
            "endblock" => {
                if let Some(start_loc) = block_locs.pop() {
                    let start_line_col = line_index.line_col(start_loc.start());
                    let end_line_col = line_index.line_col(command.text_range().end());
                    let kind = Some(FoldingRangeKind::Region);
                    let collapsed_text = Some("block (...)".to_string());
                    let folding_range =
                        make_folding_range(start_line_col, end_line_col, kind, collapsed_text);
                    folding.push(folding_range);
                }
            }
            "endwhile" => {
                if let Some(start_loc) = while_locs.pop() {
                    let start_line_col = line_index.line_col(start_loc.start());
                    let end_line_col = line_index.line_col(command.text_range().end());
                    let kind = Some(FoldingRangeKind::Region);
                    let collapsed_text = Some("while (...)".to_string());
                    let folding_range =
                        make_folding_range(start_line_col, end_line_col, kind, collapsed_text);
                    folding.push(folding_range);
                }
            }
            "endforeach" => {
                if let Some(start_loc) = for_each_locs.pop() {
                    let start_line_col = line_index.line_col(start_loc.start());
                    let end_line_col = line_index.line_col(command.text_range().end());
                    let kind = Some(FoldingRangeKind::Region);
                    let collapsed_text = Some("foreach (...)".to_string());
                    let folding_range =
                        make_folding_range(start_line_col, end_line_col, kind, collapsed_text);
                    folding.push(folding_range);
                }
            }

            "endif" => {
                if let Some(start_loc) = if_locs.pop() {
                    let start_line_col = line_index.line_col(start_loc.start());
                    let end_line_col = line_index.line_col(command.text_range().end());
                    let kind = Some(FoldingRangeKind::Region);
                    let collapsed_text = Some("if(...) (...)".to_string());
                    let folding_range =
                        make_folding_range(start_line_col, end_line_col, kind, collapsed_text);
                    folding.push(folding_range);
                }
            }
            _ => {}
        }
    }

    for bracket_comment in cmake_script.tokens_with_same_kind(&SyntaxKind::BRACKET_COMMENT) {
        let start_line_col = line_index.line_col(bracket_comment.text_range().start());
        let end_line_col = line_index.line_col(bracket_comment.text_range().end());
        let kind = Some(FoldingRangeKind::Comment);
        let collapsed_text = Some("#[[ ...".to_string());
        folding.push(make_folding_range(start_line_col, end_line_col, kind, collapsed_text));
    }

    folding
}

fn make_folding_range(
    start: LineCol,
    end: LineCol,
    kind: Option<FoldingRangeKind>,
    collapsed_text: Option<String>,
) -> FoldingRange {
    FoldingRange {
        start_line: start.line,
        start_character: Some(start.col),
        end_line: end.line,
        end_character: Some(end.col),
        kind,
        collapsed_text,
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_folding_functions() {
        let inputs = vec!["function(hello)\n\nendfunction()"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let folding_ranges = collect_folding_ranges(&cmake_script, &line_index);
            assert_eq!(folding_ranges.len(), 1);
            assert_eq!(folding_ranges[0].kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_macro() {
        let inputs = vec!["macro(hello)\n\nendmacro()"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let folding_ranges = collect_folding_ranges(&cmake_script, &line_index);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_block() {
        let inputs = vec!["block(hello)\n\nendblock()"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let folding_ranges = collect_folding_ranges(&cmake_script, &line_index);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_while() {
        let inputs = vec!["while(hello)\n\nendwhile()"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let folding_ranges = collect_folding_ranges(&cmake_script, &line_index);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_foreach() {
        let inputs = vec!["foreach(hello)\n\nendforeach()"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let folding_ranges = collect_folding_ranges(&cmake_script, &line_index);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_if() {
        let inputs = vec!["if(hello)\n\nendif()"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let folding_ranges = collect_folding_ranges(&cmake_script, &line_index);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_bracket_comment() {
        let inputs = vec![
            "#[===[Cmake \n guru]===]",
            "#[===[Cmake \n\n\n guru]===]",
            "#[===[Cmake \n\n\n guru ]==] ]===]",
        ];

        for input in inputs {
            let line_index = LineIndex::new(input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let folding_ranges = collect_folding_ranges(&cmake_script, &line_index);
            assert_eq!(folding_ranges.len(), 1);
            assert_eq!(folding_ranges[0].kind, Some(FoldingRangeKind::Comment));
        }
    }
}
