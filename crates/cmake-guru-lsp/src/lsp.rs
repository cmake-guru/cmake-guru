use std::collections::HashMap;
use std::error::Error;

use cmake_guru_syntax::ast::CmakeModule;

use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::Notification;
use lsp_server::Request;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidCloseTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;
use lsp_types::InitializeParams;
use lsp_types::ServerCapabilities;

use anyhow::Result;
use lsp_types::TextDocumentSyncCapability;
use lsp_types::TextDocumentSyncKind;

pub fn start_lsp() -> Result<(), Box<dyn Error + Sync + Send>> {
    Lsp::new().run()
}

pub(crate) struct Lsp {
    pub(crate) documents: HashMap<String, CmakeModule>,
}

impl Lsp {
    fn new() -> Self {
        Lsp {
            documents: HashMap::default(),
        }
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error + Sync + Send>> {
        let (connection, io_threads) = Connection::stdio();
        let capabilities = ServerCapabilities {
            text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
            hover_provider: Some(lsp_types::HoverProviderCapability::Simple(true)),
            ..Default::default()
        };

        let params = connection.initialize(serde_json::to_value(capabilities)?)?;
        self.main_event_loop(&connection, params)?;
        io_threads.join()?;
        Ok(())
    }

    fn main_event_loop(
        &mut self,
        connection: &Connection,
        params: serde_json::Value,
    ) -> std::result::Result<(), Box<dyn Error + Sync + Send>> {
        let _init: InitializeParams = serde_json::from_value(params)?;
        for message in connection.receiver.iter() {
            match message {
                Message::Request(request) => {
                    if connection.handle_shutdown(&request)? {
                        break;
                    }

                    if self.handle_request(connection, request).is_err() {}
                }
                Message::Notification(notification) => {
                    if notification.method == "exit" {
                        break;
                    }

                    if self.handle_notification(connection, notification).is_err() {}
                }
                Message::Response(_) => {}
            }
        }
        Ok(())
    }

    fn handle_request(&self, _connection: &Connection, _request: Request) -> Result<()> {
        Ok(())
    }

    fn handle_notification(
        &mut self,
        connection: &Connection,
        notification: Notification,
    ) -> Result<()> {
        match notification.method.as_str() {
            "textDocument/didOpen" => {
                if let Ok(params) =
                    serde_json::from_value::<DidOpenTextDocumentParams>(notification.params)
                {
                    self.on_document_did_open(connection, &params)?;
                }
            }
            "textDocument/didChange" => {
                if let Ok(params) =
                    serde_json::from_value::<DidChangeTextDocumentParams>(notification.params)
                {
                    self.on_document_did_change(connection, &params)?;
                }
            }
            "textDocument/didClose" => {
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
