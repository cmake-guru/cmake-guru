use lsp_server::Connection;
use lsp_server::Notification;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidCloseTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;

use anyhow::Result;

use crate::lsp::Lsp;

const DOCUMENT_DID_OPEN: &str = "textDocument/didOpen";
const DOCUMENT_DID_CHANGE: &str = "textDocument/didChange";
const DOCUMENT_DID_CLOSE: &str = "textDocument/didClose";

impl Lsp {
    pub(crate) fn handle_notification(
        &mut self,
        connection: &Connection,
        notification: Notification,
    ) -> Result<()> {
        match notification.method.as_str() {
            DOCUMENT_DID_OPEN => {
                if let Ok(params) =
                    serde_json::from_value::<DidOpenTextDocumentParams>(notification.params)
                {
                    self.on_document_did_open(connection, &params)?;
                }
            }
            DOCUMENT_DID_CHANGE => {
                if let Ok(params) =
                    serde_json::from_value::<DidChangeTextDocumentParams>(notification.params)
                {
                    self.on_document_did_change(connection, &params)?;
                }
            }
            DOCUMENT_DID_CLOSE => {
                if let Ok(params) =
                    serde_json::from_value::<DidCloseTextDocumentParams>(notification.params)
                {
                    self.documents.remove(&params.text_document.uri.to_string());
                }
            }
            _ => {}
        }
        Ok(())
    }
}
