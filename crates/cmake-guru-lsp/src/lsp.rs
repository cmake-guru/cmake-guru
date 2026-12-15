use std::collections::HashMap;
use std::error::Error;

use line_index::LineIndex;
use lsp_server::Connection;
use lsp_server::Message;
use lsp_types::Uri;
use lsp_types::notification::Exit;
use lsp_types::notification::Notification;

use cmake_guru_config::config::CmakeGuruConfig;
use cmake_guru_syntax::syntax_tree::CmakeScript;

use crate::builtin::initalize_cmake_builtin_documents;
use crate::capabilities::server_capabilities;

pub fn start_lsp(is_linter_enabled: bool) -> anyhow::Result<()> {
    Lsp::new(is_linter_enabled).run()
}

pub(crate) struct Lsp {
    pub(crate) documents: HashMap<Uri, (CmakeScript, LineIndex)>,
    pub(crate) configs: HashMap<Uri, CmakeGuruConfig>,
    pub(crate) is_linter_enabled: bool,
}

impl Lsp {
    fn new(is_linter_enabled: bool) -> Self {
        Lsp { documents: HashMap::default(), configs: HashMap::default(), is_linter_enabled }
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        let (connection, io_threads) = Connection::stdio();
        let (initialize_id, _) = match connection.initialize_start() {
            Ok(it) => it,
            Err(e) => {
                if e.channel_is_disconnected() {
                    io_threads.join()?;
                }
                return Err(e.into());
            }
        };

        let server_capabilities = server_capabilities();

        const VERSION: &str = env!("CARGO_PKG_VERSION");
        let initialize_result = lsp_types::InitializeResult {
            capabilities: server_capabilities,
            server_info: Some(lsp_types::ServerInfo {
                name: String::from("cmake-guru"),
                version: Some(VERSION.to_string()),
            }),
        };

        let initialize_result = serde_json::to_value(initialize_result).unwrap();
        if let Err(e) = connection.initialize_finish(initialize_id, initialize_result) {
            if e.channel_is_disconnected() {
                io_threads.join()?;
            }
            return Err(e.into());
        }

        initalize_cmake_builtin_documents();

        match (self.main_event_loop(&connection), io_threads.join()) {
            (Err(loop_e), Err(join_e)) => anyhow::bail!("{loop_e}\n{join_e}"),
            (Ok(_), Err(join_e)) => anyhow::bail!("{join_e}"),
            (Err(loop_e), Ok(_)) => anyhow::bail!("{loop_e}"),
            (Ok(_), Ok(_)) => {}
        }

        Ok(())
    }

    fn main_event_loop(
        &mut self,
        connection: &Connection,
    ) -> std::result::Result<(), Box<dyn Error + Sync + Send>> {
        for message in connection.receiver.iter() {
            match message {
                Message::Request(request) => {
                    if connection.handle_shutdown(&request)? {
                        break;
                    }

                    if self.handle_request(connection, request).is_err() {}
                }
                Message::Notification(notification) => {
                    if notification.method == Exit::METHOD {
                        break;
                    }

                    if self.handle_notification(connection, notification).is_err() {}
                }
                Message::Response(_) => {}
            }
        }
        Ok(())
    }
}
