use crate::lsp::Lsp;

use cmake_guru_syntax::ast::CmakeCommandNode;
use cmake_guru_syntax::ast::CmakeModule;
use cmake_guru_syntax::syntax_kind::SourceLoc;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::RequestId;
use lsp_server::Response;
use lsp_types::FoldingRange;
use lsp_types::FoldingRangeKind;
use lsp_types::FoldingRangeParams;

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
        if let Some(cmake_module) = self.documents.get(path) {
            let folding_ranges = collect_folding_ranges(cmake_module);
            let response = Response::new_ok(request_id, folding_ranges);
            connection.sender.send(Message::Response(response))?;
        }
        Ok(())
    }
}

fn collect_folding_ranges(cmake_module: &CmakeModule) -> Vec<FoldingRange> {
    let mut folding = vec![];

    let mut function_locs: Vec<SourceLoc> = vec![];
    let mut macro_locs: Vec<SourceLoc> = vec![];
    let mut block_locs: Vec<SourceLoc> = vec![];
    let mut while_locs: Vec<SourceLoc> = vec![];
    let mut for_each_locs: Vec<SourceLoc> = vec![];
    let mut if_locs: Vec<SourceLoc> = vec![];

    for node in cmake_module.nodes.iter() {
        match node {
            CmakeCommandNode::Command(command) => match command.name.to_lowercase().as_str() {
                "function" => {
                    function_locs.push(command.start_loc);
                }
                "macro" => {
                    macro_locs.push(command.start_loc);
                }
                "block" => {
                    block_locs.push(command.start_loc);
                }
                "while" => {
                    while_locs.push(command.start_loc);
                }
                "foreach" => {
                    for_each_locs.push(command.start_loc);
                }
                "if" => {
                    if_locs.push(command.start_loc);
                }
                "endfunction" => {
                    if let Some(start_loc) = function_locs.pop() {
                        let text_range = SourceLoc::range(start_loc.start, command.end_loc.end);
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("function".to_string());
                        folding.push(make_folding_range(text_range, kind, collapsed_text));
                    }
                }
                "endmacro" => {
                    if let Some(start_loc) = macro_locs.pop() {
                        let text_range = SourceLoc::range(start_loc.start, command.end_loc.end);
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("macro".to_string());
                        folding.push(make_folding_range(text_range, kind, collapsed_text));
                    }
                }
                "endblock" => {
                    if let Some(start_loc) = block_locs.pop() {
                        let text_range = SourceLoc::range(start_loc.start, command.end_loc.end);
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("block".to_string());
                        folding.push(make_folding_range(text_range, kind, collapsed_text));
                    }
                }
                "endwhile" => {
                    if let Some(start_loc) = while_locs.pop() {
                        let text_range = SourceLoc::range(start_loc.start, command.end_loc.end);
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("while(...)".to_string());
                        folding.push(make_folding_range(text_range, kind, collapsed_text));
                    }
                }
                "endforeach" => {
                    if let Some(start_loc) = for_each_locs.pop() {
                        let text_range = SourceLoc::range(start_loc.start, command.end_loc.end);
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("foreach(...)".to_string());
                        folding.push(make_folding_range(text_range, kind, collapsed_text));
                    }
                }
                "endif" => {
                    if let Some(start_loc) = if_locs.pop() {
                        let text_range = SourceLoc::range(start_loc.start, command.end_loc.end);
                        let kind = Some(FoldingRangeKind::Region);
                        let collapsed_text = Some("if(...)".to_string());
                        folding.push(make_folding_range(text_range, kind, collapsed_text));
                    }
                }
                _ => {}
            },
            CmakeCommandNode::Comment(comment) => {
                if comment.is_bracket && !comment.loc.is_one_line() {
                    let kind = Some(FoldingRangeKind::Comment);
                    let collapsed_text = Some("#[[ ...".to_string());
                    folding.push(make_folding_range(comment.loc, kind, collapsed_text));
                }
            }
        }
    }
    folding
}

fn make_folding_range(
    text_range: SourceLoc,
    kind: Option<FoldingRangeKind>,
    collapsed_text: Option<String>,
) -> FoldingRange {
    FoldingRange {
        start_line: text_range.start.line,
        start_character: Some(text_range.start.column),
        end_line: text_range.end.line,
        end_character: Some(text_range.end.column),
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
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let folding_ranges = collect_folding_ranges(&cmake_module);
            assert_eq!(folding_ranges.len(), 1);
            assert_eq!(folding_ranges[0].kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_macro() {
        let inputs = vec!["macro(hello)\n\nendmacro()"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let folding_ranges = collect_folding_ranges(&cmake_module);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_block() {
        let inputs = vec!["block(hello)\n\nendblock()"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let folding_ranges = collect_folding_ranges(&cmake_module);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_while() {
        let inputs = vec!["while(hello)\n\nendwhile()"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let folding_ranges = collect_folding_ranges(&cmake_module);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_foreach() {
        let inputs = vec!["foreach(hello)\n\nendforeach()"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let folding_ranges = collect_folding_ranges(&cmake_module);
            assert_eq!(folding_ranges.len(), 1);
            let folding_range = &folding_ranges[0];
            assert_eq!(folding_range.kind, Some(FoldingRangeKind::Region));
        }
    }

    #[test]
    fn test_folding_if() {
        let inputs = vec!["if(hello)\n\nendif()"];
        for input in inputs {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let folding_ranges = collect_folding_ranges(&cmake_module);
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
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let parser_result = parser::parse(&tokens);
            assert!(parser_result.is_ok());
            let cmake_module = parser_result.unwrap();
            let folding_ranges = collect_folding_ranges(&cmake_module);
            assert_eq!(folding_ranges.len(), 1);
            assert_eq!(folding_ranges[0].kind, Some(FoldingRangeKind::Comment));
        }
    }
}
