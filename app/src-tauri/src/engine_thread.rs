//! Thread dedicada para o `uaifoot-engine`, mantendo toda simulacao fora da
//! thread de UI do Tauri e sem realizar I/O de disco nem compressao de saves.

use std::sync::mpsc::{self, Sender};
use std::thread;

use serde::Serialize;
use thiserror::Error;
use uaifoot_engine::CalendarRequest;
use uaifoot_engine::dto::{
    AppSettings, HostPlatform, MatchStepUntilDto, NewGameRequest, UserCommandDto, ViewKey,
    advance_step, match_step, serialize_app_info, serialize_calendar, serialize_player,
    serialize_view,
};
use uaifoot_engine::novo_jogo::{new_game_from_request, preview_new_game};
use uaifoot_engine::{EngineError, GameSession};

use crate::io_thread::SaveSnapshot;

#[derive(Debug, Error)]
pub enum EngineThreadError {
    #[error("thread do motor indisponivel")]
    Disconnected,
    #[error("erro ao serializar ou ler JSON: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("nenhuma sessao ativa no motor")]
    NoActiveSession,
    #[error("pack `{0}` ausente ou ilegivel")]
    PackUnavailable(String),
    #[error(transparent)]
    Engine(#[from] EngineError),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuredEngineError {
    pub kind: &'static str,
    pub message: String,
}

impl EngineThreadError {
    /// Serializa o erro do motor em JSON estruturado para o `TauriClient` mapear
    /// para `GameClientError` e chave i18n sem expor detalhes crus na UI.
    pub fn to_ipc_string(&self) -> String {
        let kind = match self {
            Self::Disconnected => "transport",
            Self::Serialization(_) => "serialization",
            Self::NoActiveSession | Self::PackUnavailable(_) | Self::Engine(_) => "engine",
        };
        let payload = StructuredEngineError {
            kind,
            message: self.to_string(),
        };
        serde_json::to_string(&payload).unwrap_or_else(|_| self.to_string())
    }
}

enum EngineRequest {
    AppInfo {
        reply: Sender<Result<String, EngineThreadError>>,
    },
    View {
        key: ViewKey,
        reply: Sender<Result<String, EngineThreadError>>,
    },
    Calendar {
        request: CalendarRequest,
        reply: Sender<Result<String, EngineThreadError>>,
    },
    Player {
        player_id: u32,
        reply: Sender<Result<String, EngineThreadError>>,
    },
    NewGame {
        req_json: String,
        pack_bytes: Vec<u8>,
        reply: Sender<Result<(), EngineThreadError>>,
    },
    PreviewNewGame {
        req_json: String,
        pack_bytes: Vec<u8>,
        reply: Sender<Result<String, EngineThreadError>>,
    },
    SendCommand {
        cmd_json: String,
        reply: Sender<Result<(), EngineThreadError>>,
    },
    SnapshotForSave {
        reply: Sender<Result<SaveSnapshot, EngineThreadError>>,
    },
    AdvanceStep {
        reply: Sender<Result<String, EngineThreadError>>,
    },
    MatchStep {
        until_json: String,
        reply: Sender<Result<String, EngineThreadError>>,
    },
    SnapshotForAutosave {
        reply: Sender<Result<SaveSnapshot, EngineThreadError>>,
    },
    LoadSessionBytes {
        bytes: Vec<u8>,
        reply: Sender<Result<(), EngineThreadError>>,
    },
    SettingsGet {
        reply: Sender<Result<String, EngineThreadError>>,
    },
    SettingsSet {
        next_json: String,
        reply: Sender<Result<(), EngineThreadError>>,
    },
    ReplayLogJson {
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
                let mut active_session: Option<GameSession> = None;
                let mut settings = AppSettings::default();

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
                        EngineRequest::Calendar { request, reply } => {
                            let res = serialize_calendar(active_session.as_ref(), request)
                                .map_err(EngineThreadError::Serialization);
                            let _ = reply.send(res);
                        }
                        EngineRequest::Player { player_id, reply } => {
                            let res = serialize_player(active_session.as_ref(), player_id)
                                .map_err(EngineThreadError::Serialization);
                            let _ = reply.send(res);
                        }
                        EngineRequest::NewGame {
                            req_json,
                            pack_bytes,
                            reply,
                        } => {
                            // a sessao atual so e trocada se a nova nascer inteira
                            let res = serde_json::from_str::<NewGameRequest>(&req_json)
                                .map_err(EngineThreadError::Serialization)
                                .and_then(|req| {
                                    new_game_from_request(&pack_bytes, &req)
                                        .map_err(EngineThreadError::Engine)
                                })
                                .map(|session| {
                                    active_session = Some(session);
                                });
                            let _ = reply.send(res);
                        }
                        EngineRequest::PreviewNewGame {
                            req_json,
                            pack_bytes,
                            reply,
                        } => {
                            let res = serde_json::from_str::<NewGameRequest>(&req_json)
                                .map_err(EngineThreadError::Serialization)
                                .and_then(|req| {
                                    preview_new_game(&pack_bytes, &req)
                                        .map_err(EngineThreadError::Engine)
                                })
                                .and_then(|p| {
                                    serde_json::to_string(&p)
                                        .map_err(EngineThreadError::Serialization)
                                });
                            let _ = reply.send(res);
                        }
                        EngineRequest::SendCommand { cmd_json, reply } => {
                            let res = serde_json::from_str::<UserCommandDto>(&cmd_json)
                                .map_err(EngineThreadError::Serialization)
                                .and_then(|cmd| {
                                    let Some(session) = active_session.as_mut() else {
                                        return Err(EngineThreadError::NoActiveSession);
                                    };
                                    uaifoot_engine::dto::apply_user_command_dto(session, cmd)
                                        .map_err(EngineThreadError::Engine)
                                });
                            let _ = reply.send(res);
                        }
                        EngineRequest::SnapshotForSave { reply } => {
                            let res = match &active_session {
                                // o save com o dia aberto nao carrega
                                Some(session) if session.dia_aberto().is_some() => {
                                    Err(EngineError::MatchInProgress.into())
                                }
                                Some(session) => Ok(SaveSnapshot::from_parts(
                                    session.sim_state().clone(),
                                    session.replay_log().clone(),
                                    env!("CARGO_PKG_VERSION"),
                                )),
                                None => Err(EngineThreadError::NoActiveSession),
                            };
                            let _ = reply.send(res);
                        }
                        EngineRequest::AdvanceStep { reply } => {
                            let res = match active_session.as_mut() {
                                Some(session) => advance_step(session)
                                    .map_err(EngineThreadError::Engine)
                                    .and_then(|step| {
                                        serde_json::to_string(&step)
                                            .map_err(EngineThreadError::Serialization)
                                    }),
                                None => Err(EngineThreadError::NoActiveSession),
                            };
                            let _ = reply.send(res);
                        }
                        EngineRequest::MatchStep { until_json, reply } => {
                            let res = serde_json::from_str::<MatchStepUntilDto>(&until_json)
                                .map_err(EngineThreadError::Serialization)
                                .and_then(|until| {
                                    let Some(session) = active_session.as_mut() else {
                                        return Err(EngineThreadError::NoActiveSession);
                                    };
                                    let feito = match_step(session, until)
                                        .map_err(EngineThreadError::Engine)?;
                                    serde_json::to_string(&feito)
                                        .map_err(EngineThreadError::Serialization)
                                });
                            let _ = reply.send(res);
                        }
                        EngineRequest::SnapshotForAutosave { reply } => {
                            let res = match active_session.as_mut() {
                                Some(session) => session
                                    .autosave_snapshot()
                                    .map(|(state, log)| {
                                        SaveSnapshot::from_parts(
                                            state,
                                            log,
                                            env!("CARGO_PKG_VERSION"),
                                        )
                                    })
                                    .map_err(EngineThreadError::Engine),
                                None => Err(EngineThreadError::NoActiveSession),
                            };
                            let _ = reply.send(res);
                        }
                        EngineRequest::LoadSessionBytes { bytes, reply } => {
                            // Valida e instancia a nova sessao antes de tocar em `active_session`,
                            // garantindo que erros mantenham a sessao atual intacta.
                            let res = uaifoot_engine::load(&bytes)
                                .map_err(EngineThreadError::Engine)
                                .map(|session| {
                                    active_session = Some(session);
                                });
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
                        EngineRequest::ReplayLogJson { reply } => {
                            let res = match active_session.as_ref() {
                                Some(session) => serde_json::to_string(session.replay_entries())
                                    .map_err(EngineThreadError::Serialization),
                                None => Ok("[]".to_owned()),
                            };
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

    pub fn calendar_json(&self, request: CalendarRequest) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::Calendar {
                request,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn player_json(&self, player_id: u32) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::Player {
                player_id,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn new_game_json(
        &self,
        req_json: String,
        pack_bytes: Vec<u8>,
    ) -> Result<(), EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::NewGame {
                req_json,
                pack_bytes,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    pub fn preview_new_game_json(
        &self,
        req_json: String,
        pack_bytes: Vec<u8>,
    ) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::PreviewNewGame {
                req_json,
                pack_bytes,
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

    /// Clona estado e log da sessao ativa sem comprimir nem tocar em disco.
    pub fn snapshot_for_save(&self) -> Result<SaveSnapshot, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::SnapshotForSave { reply: reply_tx })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    /// Roda um dia no motor (`run_until`) e devolve o `AdvanceStepDto` em JSON.
    pub fn advance_step_json(&self) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::AdvanceStep { reply: reply_tx })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    /// Um passo da rodada ao vivo; devolve o `MatchStepOutcomeDto` em JSON.
    pub fn match_step_json(&self, until_json: String) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::MatchStep {
                until_json,
                reply: reply_tx,
            })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    /// Zera o contador de autosave e entrega estado e log para a `io_thread`
    /// gravar; so a clonagem ocorre na thread do motor.
    pub fn snapshot_for_autosave(&self) -> Result<SaveSnapshot, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::SnapshotForAutosave { reply: reply_tx })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }

    /// Carrega bytes ja validados como nova sessao ativa. Em caso de erro, a
    /// sessao anterior permanece intacta.
    pub fn load_session_bytes(&self, bytes: Vec<u8>) -> Result<(), EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::LoadSessionBytes {
                bytes,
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

    pub fn replay_log_json(&self) -> Result<String, EngineThreadError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(EngineRequest::ReplayLogJson { reply: reply_tx })
            .map_err(|_| EngineThreadError::Disconnected)?;
        reply_rx
            .recv()
            .map_err(|_| EngineThreadError::Disconnected)?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLDEN_LEGACY_V1: &[u8] = include_bytes!("../../../tests/golden/save-v1.uaifoot");

    fn load_current_golden() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../tests/golden/save-v{}.uaifoot",
            uaifoot_save::FORMAT_VERSION
        ));
        Ok(std::fs::read(path)?)
    }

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
            ViewKey::Offers,
            ViewKey::Settings,
        ] {
            let from_thread = handle.view_json(key)?;
            let from_engine = serialize_view(None, key)?;
            assert_eq!(from_thread, from_engine);
        }
        Ok(())
    }

    #[test]
    fn calendar_json_passes_the_request_to_the_engine() -> Result<(), Box<dyn std::error::Error>> {
        let request = CalendarRequest {
            year: Some(2027),
            month: Some(3),
            scope: uaifoot_engine::CalendarScope::AllCompetitions,
        };
        let bytes = load_current_golden()?;
        let session = uaifoot_engine::load(&bytes)?;
        let handle = EngineHandle::spawn()?;
        handle.load_session_bytes(bytes)?;
        let raw = handle.calendar_json(request)?;
        assert_eq!(raw, serialize_calendar(Some(&session), request)?);
        assert_ne!(raw, handle.view_json(ViewKey::Calendar)?);
        Ok(())
    }

    #[test]
    fn player_json_passes_the_id_to_the_engine() -> Result<(), Box<dyn std::error::Error>> {
        let bytes = load_current_golden()?;
        let session = uaifoot_engine::load(&bytes)?;
        let (id, _) = session
            .sim_state()
            .world
            .jogadores
            .iter()
            .nth(1)
            .ok_or("sem jogadores")?;
        let handle = EngineHandle::spawn()?;
        handle.load_session_bytes(bytes)?;
        assert_eq!(
            handle.player_json(id.0)?,
            serialize_player(Some(&session), id.0)?
        );
        assert!(handle.player_json(u32::MAX).is_err());
        Ok(())
    }

    fn pack_mini() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let raiz = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
        let mut files = uaifoot_engine::PackFiles::new();
        let mut dirs = vec![raiz.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir)? {
                let path = entry?.path();
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    let nome = path.strip_prefix(&raiz)?.to_string_lossy().into_owned();
                    files.insert(nome, std::fs::read(&path)?);
                }
            }
        }
        Ok(uaifoot_engine::build_pack(&files)?.0)
    }

    #[test]
    fn snapshot_for_save_is_refused_while_a_match_day_is_open()
    -> Result<(), Box<dyn std::error::Error>> {
        let handle = EngineHandle::spawn()?;
        handle.new_game_json(
            r#"{"packId":"","seed":"42","modo":"livre"}"#.to_owned(),
            pack_mini()?,
        )?;
        handle.send_command_json(r#"{"type":"escolherClube","data":{"clubId":0}}"#.to_owned())?;
        for _ in 0..366 {
            let step: serde_json::Value = serde_json::from_str(&handle.advance_step_json()?)?;
            if step["stop"] == "preMatch" {
                assert!(matches!(
                    handle.snapshot_for_save(),
                    Err(EngineThreadError::Engine(EngineError::MatchInProgress))
                ));
                handle.send_command_json(r#"{"type":"iniciarPartida"}"#.to_owned())?;
                let um = handle.match_step_json(r#"{"type":"minutes","data":1}"#.to_owned())?;
                assert_eq!(um, r#"{"type":"played"}"#);
                let fim = handle.match_step_json(r#"{"type":"end"}"#.to_owned())?;
                assert!(fim.starts_with(r#"{"type":"dayClosed""#), "{fim}");
                assert!(
                    handle
                        .view_json(ViewKey::MatchLive)?
                        .contains(r#""finished":true"#)
                );
                assert!(handle.snapshot_for_save().is_ok());
                return Ok(());
            }
        }
        Err("sem jogo do usuario em um ano".into())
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
    fn new_game_send_and_session_snapshot_validate_payloads_and_keep_session_intact()
    -> Result<(), Box<dyn std::error::Error>> {
        let handle = EngineHandle::spawn()?;

        // pack corrompido: erro do motor e nenhuma sessao criada
        let err = handle.new_game_json(
            r#"{"packId":"sample-2027","seed":"42","modo":"carreira"}"#.to_owned(),
            b"nao e um pack".to_vec(),
        );
        assert!(matches!(err, Err(EngineThreadError::Engine(_))));

        let bad_new_game = handle.new_game_json("{invalido".to_owned(), Vec::new());
        assert!(matches!(
            bad_new_game,
            Err(EngineThreadError::Serialization(_))
        ));

        let cmd_err = handle.send_command_json(r#"{"type":"avancarDia"}"#.to_owned());
        assert!(matches!(cmd_err, Err(EngineThreadError::NoActiveSession)));
        assert!(matches!(
            handle.advance_step_json(),
            Err(EngineThreadError::NoActiveSession)
        ));

        let bad_cmd = handle.send_command_json(r#"{"type":"desconhecido"}"#.to_owned());
        assert!(matches!(bad_cmd, Err(EngineThreadError::Serialization(_))));

        assert!(matches!(
            handle.snapshot_for_save(),
            Err(EngineThreadError::NoActiveSession)
        ));

        // Carrega sessao valida a partir do save dourado
        handle.load_session_bytes(load_current_golden()?)?;
        let about_before = handle.view_json(ViewKey::About)?;
        let parsed_before: serde_json::Value = serde_json::from_str(&about_before)?;
        assert_eq!(parsed_before["hasSession"], true);

        // Tentar carregar versao incompativel falha mas mantem sessao atual intacta
        let legacy_err = handle.load_session_bytes(GOLDEN_LEGACY_V1.to_vec());
        assert!(legacy_err.is_err());
        let about_after = handle.view_json(ViewKey::About)?;
        assert_eq!(about_after, about_before);

        // Snapshot funciona com sessao ativa
        let snap = handle.snapshot_for_save()?;
        assert!(!snap.game_date.is_empty());

        // um dia por chamada, e o autosave zera o contador no motor
        let step: serde_json::Value = serde_json::from_str(&handle.advance_step_json()?)?;
        assert_ne!(step["date"].as_str().unwrap_or_default(), snap.game_date);
        assert!(step["autosaveDue"].is_boolean());
        let auto = handle.snapshot_for_autosave()?;
        assert_eq!(auto.state.world.dias_desde_autosave, 0);
        Ok(())
    }

    #[test]
    fn settings_view_and_definir_opcao_work_on_engine_thread()
    -> Result<(), Box<dyn std::error::Error>> {
        let handle = EngineHandle::spawn()?;
        handle.load_session_bytes(load_current_golden()?)?;

        let raw_before = handle.view_json(ViewKey::Settings)?;
        let before: serde_json::Value = serde_json::from_str(&raw_before)?;
        assert_eq!(before["hasSession"], true);
        assert!(before["fixed"]["packId"].is_string());
        assert!(before["fixed"]["seed"].is_string());

        // Ajustavel aceito e refletido na SettingsView
        handle.send_command_json(
            r#"{"type":"definirOpcao","data":{"chave":"caos","valor":"80"}}"#.to_owned(),
        )?;
        handle.send_command_json(
            r#"{"type":"definirOpcao","data":{"chave":"autosaveDias","valor":"15"}}"#.to_owned(),
        )?;
        let raw_after = handle.view_json(ViewKey::Settings)?;
        let after: serde_json::Value = serde_json::from_str(&raw_after)?;
        assert_eq!(after["adjustable"]["caos"], 80);
        assert_eq!(after["adjustable"]["autosaveDias"], 15);

        // Fixa recusada pelo motor
        let immutable = handle.send_command_json(
            r#"{"type":"definirOpcao","data":{"chave":"seed","valor":"999"}}"#.to_owned(),
        );
        assert!(immutable.is_err());
        Ok(())
    }

    #[test]
    fn engine_thread_error_to_ipc_string_serializes_kind_and_message()
    -> Result<(), Box<dyn std::error::Error>> {
        let cases = [
            (EngineThreadError::Disconnected, "transport"),
            (EngineThreadError::NoActiveSession, "engine"),
            (
                EngineThreadError::PackUnavailable("mini".to_owned()),
                "engine",
            ),
        ];
        for (err, expected_kind) in cases {
            let parsed: serde_json::Value = serde_json::from_str(&err.to_ipc_string())?;
            assert_eq!(parsed["kind"], expected_kind);
            assert!(!parsed["message"].as_str().unwrap_or_default().is_empty());
        }
        let bad_json_err = serde_json::from_str::<serde_json::Value>("{")
            .err()
            .ok_or("esperava erro de JSON")?;
        let ser_parsed: serde_json::Value =
            serde_json::from_str(&EngineThreadError::Serialization(bad_json_err).to_ipc_string())?;
        assert_eq!(ser_parsed["kind"], "serialization");
        Ok(())
    }

    #[test]
    fn replay_log_json_returns_empty_without_session_and_entries_with_active_session()
    -> Result<(), Box<dyn std::error::Error>> {
        let handle = EngineHandle::spawn()?;
        assert_eq!(handle.replay_log_json()?, "[]");

        handle.load_session_bytes(load_current_golden()?)?;
        handle.send_command_json(
            r#"{"type":"definirOpcao","data":{"chave":"caos","valor":"70"}}"#.to_owned(),
        )?;
        let entries: Vec<serde_json::Value> = serde_json::from_str(&handle.replay_log_json()?)?;
        assert!(!entries.is_empty());
        Ok(())
    }
}
