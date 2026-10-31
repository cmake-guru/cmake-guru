use crate::lsp::Lsp;

use lsp_server::Connection;
use lsp_types::FoldingRangeParams;
use lsp_types::request::FoldingRangeRequest;
use lsp_types::request::Request;

use anyhow::Result;

impl Lsp {
    pub(crate) fn handle_request(
        &mut self,
        connection: &Connection,
        request: lsp_server::Request,
    ) -> Result<()> {
        if request.method.as_str() == FoldingRangeRequest::METHOD
            && let Ok(params) = serde_json::from_value::<FoldingRangeParams>(request.params)
        {
            self.on_folding_range_request(request.id, connection, &params)?;
        }
        Ok(())
    }
}
