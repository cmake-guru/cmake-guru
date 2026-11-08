use crate::lsp::Lsp;

use lsp_server::Connection;
use lsp_types::DocumentSymbolParams;
use lsp_types::FoldingRangeParams;
use lsp_types::request::DocumentSymbolRequest;
use lsp_types::request::FoldingRangeRequest;
use lsp_types::request::Request;

use anyhow::Result;

impl Lsp {
    pub(crate) fn handle_request(
        &mut self,
        connection: &Connection,
        request: lsp_server::Request,
    ) -> Result<()> {
        match request.method.as_str() {
            FoldingRangeRequest::METHOD => {
                let params = serde_json::from_value::<FoldingRangeParams>(request.params)?;
                self.on_folding_range_request(request.id, connection, &params)
            }
            DocumentSymbolRequest::METHOD => {
                let params = serde_json::from_value::<DocumentSymbolParams>(request.params)?;
                self.on_document_symbols_request(request.id, connection, &params)
            }
            _ => Ok(()),
        }
    }
}
