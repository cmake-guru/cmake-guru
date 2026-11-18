use crate::lsp::Lsp;

use cmake_guru_sema::sema;
use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;

use line_index::LineIndex;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidCloseTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;
use lsp_types::Position;
use lsp_types::PublishDiagnosticsParams;
use lsp_types::notification::Notification;
use lsp_types::notification::PublishDiagnostics;

use anyhow::Result;

impl Lsp {
    pub(crate) fn handle_document_did_open(
        &mut self,
        connection: &Connection,
        params: &DidOpenTextDocumentParams,
    ) -> Result<()> {
        let uri = &params.text_document.uri;
        let path = &uri.path().to_string();
        let full_text = &params.text_document.text;
        let lsp_diagnostics = self.process_and_map_document(path, full_text);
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
        connection: &Connection,
        params: &DidChangeTextDocumentParams,
    ) -> Result<()> {
        if params.content_changes.is_empty() {
            return Ok(());
        }

        let uri = &params.text_document.uri;
        let path = &uri.path().to_string();
        let change = &params.content_changes[0];
        let full_text = &change.text;
        let lsp_diagnostics = self.process_and_map_document(path, full_text);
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
        params: &DidCloseTextDocumentParams,
    ) -> Result<()> {
        self.documents.remove(&params.text_document.uri.to_string());
        Ok(())
    }

    fn process_and_map_document(
        &mut self,
        path: &String,
        content: &str,
    ) -> Vec<lsp_types::Diagnostic> {
        let line_index = LineIndex::new(content);
        let tokenizer_result = lexer::tokenize(content);
        if let Err(diagnostic) = tokenizer_result {
            let start_line_col = line_index.line_col(diagnostic.text_range.start());
            let end_line_col = line_index.line_col(diagnostic.text_range.end());
            let range = lsp_types::Range::new(
                Position::new(start_line_col.line, start_line_col.col),
                Position::new(end_line_col.line, end_line_col.col),
            );
            return vec![lsp_types::Diagnostic::new_simple(range, diagnostic.message)];
        }

        let tokens = tokenizer_result.unwrap();
        let (cmake_script, mut diags) = parser::parse(&tokens);
        let mut sema_diags = sema::sema(&cmake_script);
        diags.append(&mut sema_diags);

        let mut lsp_diagnostics = vec![];
        for diag in diags {
            let start_line_col = line_index.line_col(diag.text_range.start());
            let end_line_col = line_index.line_col(diag.text_range.end());
            let range = lsp_types::Range::new(
                Position::new(start_line_col.line, start_line_col.col),
                Position::new(end_line_col.line, end_line_col.col),
            );
            lsp_diagnostics.push(lsp_types::Diagnostic::new_simple(range, diag.message));
        }

        self.documents.insert(path.to_owned(), (cmake_script, line_index));

        lsp_diagnostics
    }
}
