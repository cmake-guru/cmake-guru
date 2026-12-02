use crate::lsp::Lsp;

use anyhow::Result;
use line_index::LineIndex;
use lsp_server::Message;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidCloseTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;
use lsp_types::Position;
use lsp_types::PublishDiagnosticsParams;
use lsp_types::Uri;
use lsp_types::notification::Notification;
use lsp_types::notification::PublishDiagnostics;

use cmake_guru_sema::sema;
use cmake_guru_syntax::parse_cmake_text;

impl Lsp {
    pub(crate) fn handle_document_did_open(
        &mut self,
        connection: &lsp_server::Connection,
        notification: lsp_server::Notification,
    ) -> Result<()> {
        let params = serde_json::from_value::<DidOpenTextDocumentParams>(notification.params)?;
        let uri = &params.text_document.uri;
        let full_text = &params.text_document.text;
        let lsp_diagnostics = self.process_and_map_document(uri.clone(), full_text);
        let diagnostic_params = PublishDiagnosticsParams::new(uri.clone(), lsp_diagnostics, None);
        let notification = lsp_server::Notification::new(
            PublishDiagnostics::METHOD.to_string(),
            diagnostic_params,
        );
        connection.sender.send(Message::Notification(notification))?;
        Ok(())
    }

    pub(crate) fn handle_document_did_change(
        &mut self,
        connection: &lsp_server::Connection,
        notification: lsp_server::Notification,
    ) -> Result<()> {
        let params = serde_json::from_value::<DidChangeTextDocumentParams>(notification.params)?;
        if params.content_changes.is_empty() {
            return Ok(());
        }

        let uri = &params.text_document.uri;
        let change = &params.content_changes[0];
        let full_text = &change.text;
        let lsp_diagnostics = self.process_and_map_document(uri.clone(), full_text);
        let diagnostic_params = PublishDiagnosticsParams::new(uri.clone(), lsp_diagnostics, None);
        let notification = lsp_server::Notification::new(
            PublishDiagnostics::METHOD.to_string(),
            diagnostic_params,
        );
        connection.sender.send(Message::Notification(notification))?;
        Ok(())
    }

    pub(crate) fn handle_document_did_close(
        &mut self,
        notification: lsp_server::Notification,
    ) -> Result<()> {
        let params = serde_json::from_value::<DidCloseTextDocumentParams>(notification.params)?;
        self.documents.remove(&params.text_document.uri);
        Ok(())
    }

    fn process_and_map_document(&mut self, path: Uri, content: &str) -> Vec<lsp_types::Diagnostic> {
        let line_index = LineIndex::new(content);
        let (cmake_script, mut diags) = parse_cmake_text(content);
        let sema_diags = sema::sema(&cmake_script);
        diags.extend(sema_diags);

        let mut lsp_diagnostics = Vec::with_capacity(diags.len());
        for diag in diags {
            let start_line_col = line_index.line_col(diag.text_range().start());
            let end_line_col = line_index.line_col(diag.text_range().end());
            let range = lsp_types::Range::new(
                Position::new(start_line_col.line, start_line_col.col),
                Position::new(end_line_col.line, end_line_col.col),
            );

            let mut lsp_diag = lsp_types::Diagnostic::new_simple(range, diag.message().to_string());
            if diag.has_deprecated_tag() {
                lsp_diag.tags = Some(vec![lsp_types::DiagnosticTag::DEPRECATED]);
            }
            lsp_diagnostics.push(lsp_diag);
        }

        self.documents.insert(path, (cmake_script, line_index));
        lsp_diagnostics
    }
}
