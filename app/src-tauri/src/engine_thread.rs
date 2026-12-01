//! Thread dedicada para o `uaifoot-engine`, mantendo toda simulacao fora da
//! thread de UI do Tauri.

use std::sync::mpsc::{self, Sender};
use std::thread;

use serde::Serialize;
use thiserror::Error;
use uaifoot_engine::GameSession;

/// Metadados minimos devolvidos na rota Sobre (mesmo contrato de `uaifoot-web`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub app_version: String,
    pub pack_id: Option<String>,
    pub platform: &'static str,
}

#[derive(Debug, Error)]
pub enum EngineThreadError {
    #[error("thread do motor indisponivel")]
    Disconnected,
    #[error("erro ao serializar resposta JSON: {0}")]
    Serialization(#[from] serde_json::Error),
}

enum EngineRequest {
    AppInfo {
        reply: Sender<Result<String, EngineThreadError>>,
    },
}

/// Handle clonavel e `Send + Sync` armazenado no estado do Tauri.
#[derive(Clone)]
pub struct EngineHandle {
    tx: Sender<EngineRequest>,
}

impl EngineHandle {
    /// Inicia a thread dedicada do motor.
    pub fn spawn() -> Result<Self, std::io::Error> {
        let (tx, rx) = mpsc::channel::<EngineRequest>();
        thread::Builder::new()
            .name("uaifoot-engine".to_owned())
            .spawn(move || {
                // Sessao ativa ficara aqui a partir das stories de novo jogo/load.
                let active_session: Option<GameSession> = None;
                while let Ok(req) = rx.recv() {
                    match req {
                        EngineRequest::AppInfo { reply } => {
                            let pack_id = active_session.as_ref().map(|_| "ativo".to_owned());
                            let dto = AppInfoDto {
                                app_version: env!("CARGO_PKG_VERSION").to_owned(),
                                pack_id,
                                platform: "desktop",
                            };
                            let res = serde_json::to_string(&dto)
                                .map_err(EngineThreadError::Serialization);
                            let _ = reply.send(res);
                        }
                    }
                }
            })?;
        Ok(Self { tx })
    }

    pub fn app_info_json(&self) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::AppInfo { reply: reply_tx })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_json_matches_camel_case_contract() -> Result<(), Box<dyn std::error::Error>> {
        let handle = EngineHandle::spawn()?;
        let raw = handle.app_info_json()?;
        let parsed: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(parsed["appVersion"], env!("CARGO_PKG_VERSION"));
        assert!(parsed["packId"].is_null());
        assert_eq!(parsed["platform"], "desktop");
        Ok(())
    }
}
