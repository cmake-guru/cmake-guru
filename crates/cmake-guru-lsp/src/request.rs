use crate::lsp::Lsp;

use lsp_server::Connection;
use lsp_types::request::Completion;
use lsp_types::request::DocumentSymbolRequest;
use lsp_types::request::FoldingRangeRequest;
use lsp_types::request::GotoDefinition;
use lsp_types::request::HoverRequest;
use lsp_types::request::InlayHintRequest;
use lsp_types::request::References;
use lsp_types::request::Request;

use anyhow::Result;

impl Lsp {
    pub(crate) fn handle_request(
        &mut self,
        connection: &Connection,
        request: lsp_server::Request,
    ) -> Result<()> {
        match request.method.as_str() {
            Completion::METHOD => self.on_completion_request(request, connection),
            GotoDefinition::METHOD => self.on_go_to_definition_request(request, connection),
            References::METHOD => self.on_references_request(request, connection),
            FoldingRangeRequest::METHOD => self.on_folding_range_request(request, connection),
            DocumentSymbolRequest::METHOD => self.on_document_symbols_request(request, connection),
            HoverRequest::METHOD => self.on_hover_request(request, connection),
            InlayHintRequest::METHOD => self.on_inlay_hint_request(request, connection),
            _ => Ok(()),
        }
    }
}
