//! Thread dedicada para o `uaifoot-engine`, mantendo toda simulacao fora da
//! thread de UI do Tauri.

use std::collections::BTreeMap;
use std::sync::mpsc::{self, Sender};
use std::thread;

use thiserror::Error;
use uaifoot_engine::GameSession;
use uaifoot_engine::dto::{
    AppSettings, HostPlatform, NewGameRequest, SaveSlotMeta, UserCommandDto, ViewKey,
    serialize_app_info, serialize_view,
};

#[derive(Debug, Error)]
pub enum EngineThreadError {
    #[error("thread do motor indisponivel")]
    Disconnected,
    #[error("erro ao serializar ou ler JSON: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("nenhuma sessao ativa no motor")]
    NoActiveSession,
    #[error("save `{0}` nao encontrado")]
    SaveNotFound(String),
    #[error("operacao `{0}` requer um pack carregado (disponivel a partir da Story 6.6)")]
    PackRequired(&'static str),
}

enum EngineRequest {
    AppInfo {
        reply: Sender<Result<String, EngineThreadError>>,
    },
    View {
        key: ViewKey,
        reply: Sender<Result<String, EngineThreadError>>,
    },
    NewGame {
        req_json: String,
        reply: Sender<Result<(), EngineThreadError>>,
    },
    SendCommand {
        cmd_json: String,
        reply: Sender<Result<(), EngineThreadError>>,
    },
    SavesList {
        reply: Sender<Result<String, EngineThreadError>>,
    },
    SavesLoad {
        id: String,
        reply: Sender<Result<(), EngineThreadError>>,
    },
    SavesExportBytes {
        id: String,
        reply: Sender<Result<Vec<u8>, EngineThreadError>>,
    },
    SettingsGet {
        reply: Sender<Result<String, EngineThreadError>>,
    },
    SettingsSet {
        next_json: String,
        reply: Sender<Result<(), EngineThreadError>>,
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
                let active_session: Option<GameSession> = None;
                let mut settings = AppSettings::default();
                let saves: BTreeMap<String, Vec<u8>> = BTreeMap::new();

                while let Ok(req) = rx.recv() {
                    match req {
                        EngineRequest::AppInfo { reply } => {
                            let res =
                                serialize_app_info(active_session.as_ref(), HostPlatform::Desktop)
                                    .map_err(EngineThreadError::Serialization);
                            let _ = reply.send(res);
                        }
                        EngineRequest::View { key, reply } => {
                            let res = serialize_view(active_session.as_ref(), key)
                                .map_err(EngineThreadError::Serialization);
                            let _ = reply.send(res);
                        }
                        EngineRequest::NewGame { req_json, reply } => {
                            let res = serde_json::from_str::<NewGameRequest>(&req_json)
                                .map_err(EngineThreadError::Serialization)
                                .and(Err(EngineThreadError::PackRequired("new_game")));
                            let _ = reply.send(res);
                        }
                        EngineRequest::SendCommand { cmd_json, reply } => {
                            let res = serde_json::from_str::<UserCommandDto>(&cmd_json)
                                .map_err(EngineThreadError::Serialization)
                                .and_then(|_| {
                                    if active_session.is_none() {
                                        Err(EngineThreadError::NoActiveSession)
                                    } else {
                                        Ok(())
                                    }
                                });
                            let _ = reply.send(res);
                        }
                        EngineRequest::SavesList { reply } => {
                            let list: Vec<SaveSlotMeta> = Vec::new();
                            let res = serde_json::to_string(&list)
                                .map_err(EngineThreadError::Serialization);
                            let _ = reply.send(res);
                        }
                        EngineRequest::SavesLoad { id, reply } => {
                            let res = if saves.contains_key(&id) {
                                Ok(())
                            } else {
                                Err(EngineThreadError::SaveNotFound(id))
                            };
                            let _ = reply.send(res);
                        }
                        EngineRequest::SavesExportBytes { id, reply } => {
                            let res = saves
                                .get(&id)
                                .cloned()
                                .ok_or(EngineThreadError::SaveNotFound(id));
                            let _ = reply.send(res);
                        }
                        EngineRequest::SettingsGet { reply } => {
                            let res = serde_json::to_string(&settings)
                                .map_err(EngineThreadError::Serialization);
                            let _ = reply.send(res);
                        }
                        EngineRequest::SettingsSet { next_json, reply } => {
                            let res = serde_json::from_str::<AppSettings>(&next_json)
                                .map_err(EngineThreadError::Serialization)
                                .map(|next| {
                                    settings = next;
                                });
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

    pub fn view_json(&self, key: ViewKey) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::View {
                key,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn new_game_json(&self, req_json: String) -> Result<(), EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::NewGame {
                req_json,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn send_command_json(&self, cmd_json: String) -> Result<(), EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::SendCommand {
                cmd_json,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn saves_list_json(&self) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::SavesList { reply: reply_tx })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn saves_load(&self, id: String) -> Result<(), EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::SavesLoad {
                id,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn saves_export_bytes(&self, id: String) -> Result<Vec<u8>, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::SavesExportBytes {
                id,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn settings_get_json(&self) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::SettingsGet { reply: reply_tx })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn settings_set_json(&self, next_json: String) -> Result<(), EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::SettingsSet {
                next_json,
                reply: reply_tx,
            })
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

    #[test]
    fn view_json_matches_engine_canonical_serialization() -> Result<(), Box<dyn std::error::Error>>
    {
        let handle = EngineHandle::spawn()?;
        for key in [
            ViewKey::About,
            ViewKey::Home,
            ViewKey::Inbox,
            ViewKey::Calendar,
            ViewKey::Career,
        ] {
            let from_thread = handle.view_json(key)?;
            let from_engine = serialize_view(None, key)?;
            assert_eq!(from_thread, from_engine);
        }
        Ok(())
    }

    #[test]
    fn settings_roundtrip_on_engine_thread() -> Result<(), Box<dyn std::error::Error>> {
        let handle = EngineHandle::spawn()?;
        let initial = handle.settings_get_json()?;
        let parsed: serde_json::Value = serde_json::from_str(&initial)?;
        assert_eq!(parsed["theme"], "dark");
        assert_eq!(parsed["fontScale"], 1.0);

        handle.settings_set_json(r#"{"theme":"light","fontScale":1.15}"#.to_owned())?;
        let updated = handle.settings_get_json()?;
        let parsed_updated: serde_json::Value = serde_json::from_str(&updated)?;
        assert_eq!(parsed_updated["theme"], "light");
        assert_eq!(parsed_updated["fontScale"], 1.15);
        Ok(())
    }

    #[test]
    fn new_game_send_and_saves_commands_validate_payloads_and_state()
    -> Result<(), Box<dyn std::error::Error>> {
        let handle = EngineHandle::spawn()?;

        let err = handle
            .new_game_json(r#"{"packId":"sample-2027","seed":"42","modo":"carreira"}"#.to_owned());
        assert!(matches!(
            err,
            Err(EngineThreadError::PackRequired("new_game"))
        ));

        let bad_new_game = handle.new_game_json("{invalido".to_owned());
        assert!(matches!(
            bad_new_game,
            Err(EngineThreadError::Serialization(_))
        ));

        let cmd_err = handle.send_command_json(r#"{"type":"avancarDia"}"#.to_owned());
        assert!(matches!(cmd_err, Err(EngineThreadError::NoActiveSession)));

        let bad_cmd = handle.send_command_json(r#"{"type":"desconhecido"}"#.to_owned());
        assert!(matches!(bad_cmd, Err(EngineThreadError::Serialization(_))));

        assert_eq!(handle.saves_list_json()?, "[]");
        assert!(matches!(
            handle.saves_load("slot-1".to_owned()),
            Err(EngineThreadError::SaveNotFound(id)) if id == "slot-1"
        ));
        assert!(matches!(
            handle.saves_export_bytes("slot-1".to_owned()),
            Err(EngineThreadError::SaveNotFound(id)) if id == "slot-1"
        ));
        Ok(())
    }
}
