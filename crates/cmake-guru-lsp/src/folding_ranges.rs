use crate::lsp::Lsp;

use line_index::LineCol;
use line_index::LineIndex;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::RequestId;
use lsp_server::Response;
use lsp_types::FoldingRange;
use lsp_types::FoldingRangeKind;
use lsp_types::FoldingRangeParams;

use cmake_guru_syntax::ast::CmakeScript;
use cmake_guru_syntax::ast::CommandOrToken;
use cmake_guru_syntax::syntax_kind::SyntaxKind;
use cmake_guru_syntax::text_range::TextSize;

use anyhow::Result;

impl Lsp {
    pub(crate) fn on_folding_range_request(
        &mut self,
        request_id: RequestId,
        connection: &Connection,
        params: &FoldingRangeParams,
    ) -> Result<()> {
        let uri = &params.text_document.uri;
        let path = &uri.path().to_string();
        if let Some((cmake_script, line_index)) = self.documents.get(path) {
            let folding_ranges = collect_folding_ranges(cmake_script, line_index);
            let response = Response::new_ok(request_id, folding_ranges);
            connection.sender.send(Message::Response(response))?;
        }
        Ok(())
    }
}

fn collect_folding_ranges(cmake_module: &CmakeScript, line_index: &LineIndex) -> Vec<FoldingRange> {
    let mut folding = vec![];

    let mut function_locs: Vec<TextSize> = vec![];
    let mut macro_locs: Vec<TextSize> = vec![];
    let mut block_locs: Vec<TextSize> = vec![];
    let mut while_locs: Vec<TextSize> = vec![];
    let mut for_each_locs: Vec<TextSize> = vec![];
    let mut if_locs: Vec<TextSize> = vec![];

    for node in cmake_module.elements() {
        match node {
            CommandOrToken::Node(command) => match command.name().text().to_lowercase().as_str() {
                "function" => {
                    function_locs.push(command.start_loc());
                }
                "macro" => {
                    macro_locs.push(command.start_loc());
                }
                "block" => {
                    block_locs.push(command.start_loc());
                }
                "while" => {
                    while_locs.push(command.start_loc());
                }
                "foreach" => {
                    for_each_locs.push(command.start_loc());
                }
                "if" => {
                    if_locs.push(command.start_loc());
                }
                "endfunction" => {
                    if let Some(start_loc) = function_locs.pop() {
                        let start_line_col = line_index.line_col(start_loc.into());
                        let end_line_col = line_index.line_col(command.end_loc().into());
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("function".to_string());
                        folding.push(make_folding_range(
                            start_line_col,
                            end_line_col,
                            kind,
                            collapsed_text,
                        ));
                    }
                }
                "endmacro" => {
                    if let Some(start_loc) = macro_locs.pop() {
                        let start_line_col = line_index.line_col(start_loc.into());
                        let end_line_col = line_index.line_col(command.end_loc().into());
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("macro".to_string());
                        folding.push(make_folding_range(
                            start_line_col,
                            end_line_col,
                            kind,
                            collapsed_text,
                        ));
                    }
                }
                "endblock" => {
                    if let Some(start_loc) = block_locs.pop() {
                        let start_line_col = line_index.line_col(start_loc.into());
                        let end_line_col = line_index.line_col(command.end_loc().into());
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("block".to_string());
                        folding.push(make_folding_range(
                            start_line_col,
                            end_line_col,
                            kind,
                            collapsed_text,
                        ));
                    }
                }
                "endwhile" => {
                    if let Some(start_loc) = while_locs.pop() {
                        let start_line_col = line_index.line_col(start_loc.into());
                        let end_line_col = line_index.line_col(command.end_loc().into());
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("while(...)".to_string());
                        folding.push(make_folding_range(
                            start_line_col,
                            end_line_col,
                            kind,
                            collapsed_text,
                        ));
                    }
                }
                "endforeach" => {
                    if let Some(start_loc) = for_each_locs.pop() {
                        let start_line_col = line_index.line_col(start_loc.into());
                        let end_line_col = line_index.line_col(command.end_loc().into());
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("foreach(...)".to_string());
                        folding.push(make_folding_range(
                            start_line_col,
                            end_line_col,
                            kind,
                            collapsed_text,
                        ));
                    }
                }
                "endif" => {
                    if let Some(start_loc) = if_locs.pop() {
                        let start_line_col = line_index.line_col(start_loc.into());
                        let end_line_col = line_index.line_col(command.end_loc().into());
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("if(...)".to_string());
                        folding.push(make_folding_range(
                            start_line_col,
                            end_line_col,
                            kind,
                            collapsed_text,
                        ));
                    }
                }
                _ => {}
            },
            CommandOrToken::Token(token) => {
                if token.kind() == SyntaxKind::BracketComment
                    && let Some(offset_end) =
                        token.offset().checked_add(TextSize::from(token.text().len()).into())
                {
                    let start_line_col = line_index.line_col(token.offset().into());
                    let end_line_col = line_index.line_col(offset_end);
                    if start_line_col.line != end_line_col.line {
                        let kind = Some(FoldingRangeKind::Comment);
                        let collapsed_text = Some("#[[ ...".to_string());
                        folding.push(make_folding_range(
                            start_line_col,
                            end_line_col,
                            kind,
                            collapsed_text,
                        ));
                    }
                }
            }
        }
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
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    use super::*;

    #[test]
    fn test_folding_functions() {
        let inputs = vec!["function(hello)\n\nendfunction()"];
        for input in inputs {
            let line_index = LineIndex::new(input);
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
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
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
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
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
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
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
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
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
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
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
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
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
            let folding_ranges = collect_folding_ranges(&cmake_script, &line_index);
            assert_eq!(folding_ranges.len(), 1);
            assert_eq!(folding_ranges[0].kind, Some(FoldingRangeKind::Comment));
        }
    }
}
