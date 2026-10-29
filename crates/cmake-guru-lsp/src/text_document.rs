use cmake_guru_sema::sema;
use cmake_guru_syntax::diagnostic::Diagnostic;
use cmake_guru_syntax::lexer;
use cmake_guru_syntax::parser;
use cmake_guru_syntax::syntax_kind::SourceLoc;

use lsp_server::Connection;
use lsp_server::Message;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;
use lsp_types::Position;
use lsp_types::PublishDiagnosticsParams;
use lsp_types::Range;
use lsp_types::notification::Notification;
use lsp_types::notification::PublishDiagnostics;

use anyhow::Result;

use crate::lsp::Lsp;

impl Lsp {
    pub(crate) fn on_document_did_open(
        &mut self,
        connection: &Connection,
        params: &DidOpenTextDocumentParams,
    ) -> Result<()> {
        let uri = &params.text_document.uri;
        let path = &uri.path().to_string();
        let full_text = &params.text_document.text;
        let lsp_diagnostics = if let Err(diagnostics) =
            self.process_and_map_document(path, full_text)
        {
            let mut lsp_diagnostics = vec![];
            for diagnostic in diagnostics.iter() {
                let error_loc = self.source_loc_to_lsp_range(diagnostic.loc);
                let error_message = diagnostic.message.to_string();
                lsp_diagnostics.push(lsp_types::Diagnostic::new_simple(error_loc, error_message));
            }
            lsp_diagnostics
        } else {
            vec![]
        };

        let diagnostic_params = PublishDiagnosticsParams::new(uri.clone(), lsp_diagnostics, None);
        let notification = lsp_server::Notification::new(
            PublishDiagnostics::METHOD.to_string(),
            diagnostic_params,
        );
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
        let lsp_diagnostics = if let Err(diagnostics) =
            self.process_and_map_document(path, full_text)
        {
            let mut lsp_diagnostics = vec![];
            for diagnostic in diagnostics.iter() {
                let error_loc = self.source_loc_to_lsp_range(diagnostic.loc);
                let error_message = diagnostic.message.to_string();
                lsp_diagnostics.push(lsp_types::Diagnostic::new_simple(error_loc, error_message));
            }
            lsp_diagnostics
        } else {
            vec![]
        };

        let diagnostic_params = PublishDiagnosticsParams::new(uri.clone(), lsp_diagnostics, None);
        let notification = lsp_server::Notification::new(
            PublishDiagnostics::METHOD.to_string(),
            diagnostic_params,
        );
        connection
            .sender
            .send(Message::Notification(notification))?;
        Ok(())
    }

    fn process_and_map_document(
        &mut self,
        path: &String,
        content: &str,
    ) -> Result<(), Vec<Diagnostic>> {
        let tokenizer_result = lexer::tokenize(content);
        if let Err(diagnostic) = tokenizer_result {
            return Err(vec![diagnostic]);
        }

        let tokens = tokenizer_result.unwrap();
        let parsing_result = parser::parse(&tokens);
        if let Err(diagnostic) = parsing_result {
            return Err(vec![diagnostic]);
        }

        let cmake_module = parsing_result.unwrap();
        sema::run_semantic_analysis(&cmake_module)?;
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
