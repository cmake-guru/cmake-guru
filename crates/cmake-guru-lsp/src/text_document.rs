use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;
use cmake_guru_syntax::syntax_kind::SourceLoc;

use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::Notification;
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
            let error_loc = self.source_loc_to_lsp_range(syntax_error.loc);
            let error_message = syntax_error.message;
            let diagnostic = lsp_types::Diagnostic::new_simple(error_loc, error_message);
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
            let error_loc = self.source_loc_to_lsp_range(syntax_error.loc);
            let error_message = syntax_error.message;
            vec![lsp_types::Diagnostic::new_simple(error_loc, error_message)]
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

    fn sync_document_map(&mut self, path: &String, content: &str) -> Result<(), Diagnostic> {
        let tokens = lexer::tokenize(content)?;
        let cmake_module = parser::parse(&tokens)?;
        self.documents.insert(path.to_owned(), cmake_module);
        Ok(())
    }

    fn source_loc_to_lsp_range(&self, loc: SourceLoc) -> lsp_types::Range {
        match loc {
            SourceLoc::Position(position) => {
                let lsp_pos = Position::new(position.line, position.column);
                Range::new(lsp_pos, lsp_pos)
            }
            SourceLoc::Range(range) => {
                let lsp_start_pos = Position::new(range.start.line, range.start.column);
                let lsp_end_pos = Position::new(range.end.line, range.end.column);
                Range::new(lsp_start_pos, lsp_end_pos)
            }
        }
    }
}
