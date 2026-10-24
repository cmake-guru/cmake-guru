use lsp_server::Connection;
use lsp_server::Request;

use anyhow::Result;

use crate::lsp::Lsp;

impl Lsp {
    pub(crate) fn handle_request(&self, _connection: &Connection, _request: Request) -> Result<()> {
        Ok(())
    }
}
