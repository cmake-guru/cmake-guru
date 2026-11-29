use crate::lsp::Lsp;

use anyhow::Result;
use line_index::LineIndex;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::DocumentSymbol;
use lsp_types::DocumentSymbolParams;
use lsp_types::Position;
use lsp_types::SymbolKind;

use cmake_guru_syntax::syntax_tree::CmakeScript;

impl Lsp {
    pub(crate) fn on_document_symbols_request(
        &mut self,
        request: Request,
        connection: &Connection,
    ) -> Result<()> {
        let params = serde_json::from_value::<DocumentSymbolParams>(request.params)?;
        let uri = &params.text_document.uri;
        let path = &uri.path().to_string();
        if let Some((cmake_script, line_index)) = self.documents.get(path) {
            let symbols = collect_document_symbols(cmake_script, line_index);
            let response = Response::new_ok(request.id, symbols);
            connection.sender.send(Message::Response(response))?;
        }
        Ok(())
    }
}

fn collect_document_symbols(
    cmake_module: &CmakeScript,
    line_index: &LineIndex,
) -> Vec<DocumentSymbol> {
    let mut symbols = vec![];
    for command in cmake_module.commands() {
        let command_name = command.name_str();
        let is_function = command_name.eq_ignore_ascii_case("function");
        if !is_function && !command_name.eq_ignore_ascii_case("macro") {
            continue;
        }

        if let Some(name) = command.first_arg() {
            let func_or_macro_name = name.name_str().unwrap_or_default();
            let text_range = command.text_range();
            let start_line_col = line_index.line_col(text_range.start());
            let end_line_col = line_index.line_col(text_range.end());
            let loc = lsp_types::Range::new(
                Position::new(start_line_col.line, start_line_col.col),
                Position::new(end_line_col.line, end_line_col.col),
            );
            let details = if is_function { "User defined function" } else { "User defined macro" };
            let symbol = make_document_symbol(func_or_macro_name, Some(details.to_string()), loc);
            symbols.push(symbol);
        }
    }
    symbols
}

#[inline]
#[allow(deprecated)]
fn make_document_symbol(
    name: String,
    detail: Option<String>,
    source_loc: lsp_types::Range,
) -> DocumentSymbol {
    DocumentSymbol {
        name,
        detail,
        kind: SymbolKind::FUNCTION,
        tags: None,
        deprecated: None,
        range: source_loc,
        selection_range: source_loc,
        children: None,
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use cmake_guru_syntax::parse_cmake_text;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_document_symbols() {
        let inputs =
            vec!["function(hello)", "function()", "macro(hello)", "macro(hello)\nfunction(hello2)"];
        let expected_symbols_count = vec![1, 0, 1, 2];
        for (index, input) in inputs.iter().enumerate() {
            let line_index = LineIndex::new(*input);
            let (cmake_script, diags) = parse_cmake_text(&input);
            assert_eq!(diags.len(), 0);
            let symbols = collect_document_symbols(&cmake_script, &line_index);
            assert_eq!(symbols.len(), expected_symbols_count[index]);
        }
    }
}
