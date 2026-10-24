use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;
use cmake_guru_syntax::syntax_error::SyntaxError;

use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::Notification;
use lsp_types::Diagnostic;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;
use lsp_types::Position;
use lsp_types::PublishDiagnosticsParams;
use lsp_types::Range;

use anyhow::Result;

use crate::lsp::Lsp;

const PUBLISH_DIAGNOSTIC: &str = "textDocument/publishDiagnostics";

impl Lsp {
    pub(crate) fn on_document_did_open(
        &mut self,
        connection: &Connection,
        params: &DidOpenTextDocumentParams,
    ) -> Result<()> {
        let uri = &params.text_document.uri;
        let path = &uri.path().to_string();
        let full_text = &params.text_document.text;
        let diagnostics = if let Err(syntax_error) = self.sync_document_map(path, full_text) {
            // TODO: Need to be updated to use line_index or track lines
            let error_loc = Range::new(Position::default(), Position::default());
            let error_message = syntax_error.to_string();
            let diagnostic = Diagnostic::new_simple(error_loc, error_message);
            vec![diagnostic]
        } else {
            vec![]
        };

        let diagnostic_params = PublishDiagnosticsParams::new(uri.clone(), diagnostics, None);
        let notification = Notification::new(PUBLISH_DIAGNOSTIC.to_string(), diagnostic_params);
        connection
            .sender
            .send(Message::Notification(notification))?;
        Ok(())
    }

    pub(crate) fn on_document_did_change(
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
        let diagnostics = if let Err(syntax_error) = self.sync_document_map(path, full_text) {
            // TODO: Need to be updated to use line_index or track lines
            let error_loc = Range::new(Position::default(), Position::default());
            let error_message = syntax_error.to_string();
            vec![Diagnostic::new_simple(error_loc, error_message)]
        } else {
            vec![]
        };

        let diagnostic_params = PublishDiagnosticsParams::new(uri.clone(), diagnostics, None);
        let notification = Notification::new(PUBLISH_DIAGNOSTIC.to_string(), diagnostic_params);
        connection
            .sender
            .send(Message::Notification(notification))?;
        Ok(())
    }

    fn sync_document_map(&mut self, path: &String, content: &str) -> Result<(), SyntaxError> {
        let tokens = lexer::tokenize(content)?;
        let cmake_module = parser::parse(&tokens)?;
        self.documents.insert(path.to_owned(), cmake_module);
        Ok(())
    }
}
