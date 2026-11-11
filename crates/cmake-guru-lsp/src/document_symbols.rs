use crate::lsp::Lsp;
use crate::source_loc_to_lsp_range;

use cmake_guru_syntax::ast::Argument;
use cmake_guru_syntax::ast::CmakeScript;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::RequestId;
use lsp_server::Response;
use lsp_types::DocumentSymbol;
use lsp_types::DocumentSymbolParams;
use lsp_types::SymbolKind;

use anyhow::Result;

impl Lsp {
    pub(crate) fn on_document_symbols_request(
        &mut self,
        request_id: RequestId,
        connection: &Connection,
        params: &DocumentSymbolParams,
    ) -> Result<()> {
        let uri = &params.text_document.uri;
        let path = &uri.path().to_string();
        if let Some(cmake_module) = self.documents.get(path) {
            let symbols = collect_document_symbols(cmake_module);
            let response = Response::new_ok(request_id, symbols);
            connection.sender.send(Message::Response(response))?;
        }
        Ok(())
    }
}

fn collect_document_symbols(cmake_module: &CmakeScript) -> Vec<DocumentSymbol> {
    let mut symbols = vec![];
    for command in cmake_module.commands() {
        if !command.name().text().eq_ignore_ascii_case("function")
            && !command.name().text().eq_ignore_ascii_case("macro")
        {
            continue;
        }

        if let Some(Argument::SingleArg(name)) = command.arguments().next() {
            let is_function = name.text().eq_ignore_ascii_case("function");
            let loc = source_loc_to_lsp_range(command.start_loc());
            let details = if is_function { "User defined function" } else { "User defined macro" };
            let symbol =
                make_document_symbol(name.text().to_string(), Some(details.to_string()), loc);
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
    use cmake_guru_syntax::lexer;
    use cmake_guru_syntax::parser;

    use super::*;

    #[test]
    fn test_document_symbols() {
        let inputs =
            vec!["function(hello)", "function()", "macro(hello)", "macro(hello)\nfunction(hello2)"];
        let expected_symbols_count = vec![1, 0, 1, 2];
        for (index, input) in inputs.iter().enumerate() {
            let tokens_result = lexer::tokenize(input);
            assert!(tokens_result.is_ok());
            let tokens = tokens_result.unwrap();
            let (cmake_script, diags) = parser::parse(&tokens);
            assert!(diags.is_empty());
            let symbols = collect_document_symbols(&cmake_script);
            assert_eq!(symbols.len(), expected_symbols_count[index]);
        }
    }
}
