use crate::lsp::Lsp;

use lsp_types::notification::DidChangeTextDocument;
use lsp_types::notification::DidCloseTextDocument;
use lsp_types::notification::DidOpenTextDocument;
use lsp_types::notification::Notification;

use anyhow::Result;

impl Lsp {
    pub(crate) fn handle_notification(
        &mut self,
        connection: &lsp_server::Connection,
        notification: lsp_server::Notification,
    ) -> Result<()> {
        match notification.method.as_str() {
            DidOpenTextDocument::METHOD => {
                self.handle_document_did_open(connection, notification)?;
            }
            DidChangeTextDocument::METHOD => {
                self.handle_document_did_change(connection, notification)?;
            }
            DidCloseTextDocument::METHOD => {
                self.handle_document_did_close(notification)?;
            }
            _ => {}
        }
        Ok(())
    }
}
