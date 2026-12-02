//! Thread dedicada de I/O de disco para saves `.uaifoot` no host desktop.
//!
//! Mantem compressao LZ4, calculo de hash `blake3`, gravacao atomica
//! (`temporario + sync_all + rename`), rotacao dos 2 ultimos autosaves e
//! leitura de cabecalho fora da thread do motor (`engine_thread.rs`) e da
//! thread de UI.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uaifoot_core::{Date, SimState};
use uaifoot_engine::dto::{SaveSlotMeta, SaveSlotStatus};
use uaifoot_save::{
    FORMAT_VERSION, LIMITE_DESCOMPRIMIDO, ReplayLog, SaveError, SaveFile, decode, decode_header,
    encode,
};

use crate::bug_report::{BugReportInputs, BugReportResult, write_bug_report_in_dir};

/// Quantidade maxima de autosaves mantidos em rotacao no desktop.
pub const MAX_AUTOSAVES: usize = 2;

const SAVE_EXT: &str = "uaifoot";
const META_SUFFIX: &str = ".meta.json";
const AUTOSAVE_PREFIX: &str = "autosave-";
/// Limite de leitura para listar cabecalhos sem carregar/descomprimir o corpo.
const HEADER_READ_LIMIT: usize = 64 * 1024;

/// Instantaneo clonado da sessao na `engine_thread` para compressao e gravacao
/// assincrona na `io_thread` (sem I/O nem compressao na thread do motor).
#[derive(Clone, Debug)]
pub struct SaveSnapshot {
    pub state: SimState,
    pub log: ReplayLog,
    pub app_version: String,
    pub club_name: String,
    pub game_date: String,
}

impl SaveSnapshot {
    /// Monta um instantaneo a partir de um `SimState` e `ReplayLog`.
    pub fn from_parts(state: SimState, log: ReplayLog, app_version: impl Into<String>) -> Self {
        let club_name = extract_club_name(&state);
        let game_date = format_date(state.world.data);
        Self {
            state,
            log,
            app_version: app_version.into(),
            club_name,
            game_date,
        }
    }
}

/// Erro tipado das operacoes da thread de I/O.
#[derive(Debug, Error)]
pub enum IoError {
    #[error("thread de I/O indisponivel")]
    Disconnected,
    #[error("identificador de slot invalido: `{0}`")]
    InvalidSlotId(String),
    #[error("save `{0}` nao encontrado")]
    SaveNotFound(String),
    #[error(transparent)]
    Save(#[from] SaveError),
    #[error("erro de disco: {0}")]
    Io(#[from] std::io::Error),
    #[error("erro ao serializar metadados: {0}")]
    Serialization(#[from] serde_json::Error),
}

/// Payload estruturado devolvido ao frontend para exibicao de mensagens i18n.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuredSaveError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found_version: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_version: Option<u32>,
}

impl IoError {
    /// Converte o erro em estrutura tipada (JSON) para tratamento i18n na UI.
    pub fn to_structured(&self) -> StructuredSaveError {
        match self {
            Self::Save(SaveError::VersaoIncompativel {
                encontrada,
                esperada,
            }) => StructuredSaveError {
                code: "incompatible_version".to_owned(),
                message: self.to_string(),
                found_version: Some(*encontrada),
                expected_version: Some(*esperada),
            },
            Self::Save(SaveError::MagicInvalido) => StructuredSaveError {
                code: "invalid_magic".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
            Self::Save(SaveError::HashDivergente) => StructuredSaveError {
                code: "hash_mismatch".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
            Self::Save(SaveError::Truncado) => StructuredSaveError {
                code: "truncated".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
            Self::Save(SaveError::LimiteExcedido { .. })
            | Self::Save(SaveError::SaveSizeBudgetExceeded { .. }) => StructuredSaveError {
                code: "limit_exceeded".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
            Self::Save(SaveError::Decodificacao(_)) => StructuredSaveError {
                code: "corrupted".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
            Self::SaveNotFound(_) => StructuredSaveError {
                code: "not_found".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
            Self::InvalidSlotId(_) => StructuredSaveError {
                code: "invalid_slot".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
            Self::Io(_) => StructuredSaveError {
                code: "io_error".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
            Self::Disconnected | Self::Serialization(_) => StructuredSaveError {
                code: "internal".to_owned(),
                message: self.to_string(),
                found_version: None,
                expected_version: None,
            },
        }
    }

    /// Serializa o erro estruturado em JSON para trafegar como `Err(String)` no Tauri.
    pub fn to_ipc_string(&self) -> String {
        serde_json::to_string(&self.to_structured()).unwrap_or_else(|_| self.to_string())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SlotSidecarMeta {
    name: String,
    club_name: String,
    game_date: String,
    app_version: String,
    pack_id: String,
    format_version: u32,
    is_autosave: bool,
    updated_at_iso: String,
}

enum IoRequest {
    ListSaves {
        reply: Sender<Result<Vec<SaveSlotMeta>, IoError>>,
    },
    SaveSlot {
        name: String,
        snapshot: Box<SaveSnapshot>,
        reply: Sender<Result<SaveSlotMeta, IoError>>,
    },
    SaveAutosave {
        snapshot: Box<SaveSnapshot>,
        reply: Sender<Result<SaveSlotMeta, IoError>>,
    },
    ReadSlotBytes {
        id: String,
        reply: Sender<Result<Vec<u8>, IoError>>,
    },
    DeleteSlot {
        id: String,
        reply: Sender<Result<(), IoError>>,
    },
    ExportSaveToPath {
        id: String,
        dest: PathBuf,
        reply: Sender<Result<(), IoError>>,
    },
    ImportSaveFromPath {
        source: PathBuf,
        slot_name: Option<String>,
        reply: Sender<Result<SaveSlotMeta, IoError>>,
    },
    ImportSaveBytes {
        bytes: Vec<u8>,
        slot_name: Option<String>,
        reply: Sender<Result<SaveSlotMeta, IoError>>,
    },
    SetSavesDir {
        dir: PathBuf,
        reply: Sender<Result<(), IoError>>,
    },
    GenerateBugReport {
        inputs: BugReportInputs,
        reply: Sender<Result<BugReportResult, IoError>>,
    },
}

/// Handle clonavel e `Send + Sync` para a thread dedicada de I/O de saves.
#[derive(Clone)]
pub struct IoHandle {
    tx: Sender<IoRequest>,
}

impl IoHandle {
    /// Inicia a thread dedicada de I/O apontando para `saves_dir`.
    pub fn spawn(saves_dir: PathBuf) -> Result<Self, std::io::Error> {
        let (tx, rx) = mpsc::channel::<IoRequest>();
        thread::Builder::new()
            .name("uaifoot-io".to_owned())
            .spawn(move || {
                let mut current_dir = saves_dir;
                let mut tmp_counter: u64 = 0;

                while let Ok(req) = rx.recv() {
                    match req {
                        IoRequest::ListSaves { reply } => {
                            let _ = reply.send(list_saves_in_dir(&current_dir));
                        }
                        IoRequest::SaveSlot {
                            name,
                            snapshot,
                            reply,
                        } => {
                            let res = write_named_slot(
                                &current_dir,
                                &name,
                                *snapshot,
                                false,
                                &mut tmp_counter,
                            );
                            let _ = reply.send(res);
                        }
                        IoRequest::SaveAutosave { snapshot, reply } => {
                            let res = write_autosave_with_rotation(
                                &current_dir,
                                *snapshot,
                                &mut tmp_counter,
                            );
                            let _ = reply.send(res);
                        }
                        IoRequest::ReadSlotBytes { id, reply } => {
                            let _ = reply.send(read_validated_slot_bytes(&current_dir, &id));
                        }
                        IoRequest::DeleteSlot { id, reply } => {
                            let _ = reply.send(delete_slot_in_dir(&current_dir, &id));
                        }
                        IoRequest::ExportSaveToPath { id, dest, reply } => {
                            let _ = reply.send(export_slot_to_path(
                                &current_dir,
                                &id,
                                &dest,
                                &mut tmp_counter,
                            ));
                        }
                        IoRequest::ImportSaveFromPath {
                            source,
                            slot_name,
                            reply,
                        } => {
                            let res = read_bounded_save_file(&source).and_then(|bytes| {
                                let fallback_name = slot_name.or_else(|| {
                                    source
                                        .file_stem()
                                        .and_then(|s| s.to_str())
                                        .map(str::to_owned)
                                });
                                import_validated_bytes(
                                    &current_dir,
                                    &bytes,
                                    fallback_name.as_deref(),
                                    &mut tmp_counter,
                                )
                            });
                            let _ = reply.send(res);
                        }
                        IoRequest::ImportSaveBytes {
                            bytes,
                            slot_name,
                            reply,
                        } => {
                            let res = import_validated_bytes(
                                &current_dir,
                                &bytes,
                                slot_name.as_deref(),
                                &mut tmp_counter,
                            );
                            let _ = reply.send(res);
                        }
                        IoRequest::SetSavesDir { dir, reply } => {
                            current_dir = dir;
                            let _ = reply.send(Ok(()));
                        }
                        IoRequest::GenerateBugReport { inputs, reply } => {
                            let res =
                                write_bug_report_in_dir(&current_dir, &inputs, &mut tmp_counter);
                            let _ = reply.send(res);
                        }
                    }
                }
            })?;
        Ok(Self { tx })
    }

    pub fn list_saves(&self) -> Result<Vec<SaveSlotMeta>, IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::ListSaves { reply: reply_tx })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn save_slot(&self, name: String, snapshot: SaveSnapshot) -> Result<SaveSlotMeta, IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::SaveSlot {
                name,
                snapshot: Box::new(snapshot),
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn save_autosave(&self, snapshot: SaveSnapshot) -> Result<SaveSlotMeta, IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::SaveAutosave {
                snapshot: Box::new(snapshot),
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn read_slot_bytes(&self, id: String) -> Result<Vec<u8>, IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::ReadSlotBytes {
                id,
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn delete_slot(&self, id: String) -> Result<(), IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::DeleteSlot {
                id,
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn export_save_to_path(&self, id: String, dest: PathBuf) -> Result<(), IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::ExportSaveToPath {
                id,
                dest,
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn import_save_from_path(
        &self,
        source: PathBuf,
        slot_name: Option<String>,
    ) -> Result<SaveSlotMeta, IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::ImportSaveFromPath {
                source,
                slot_name,
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn import_save_bytes(
        &self,
        bytes: Vec<u8>,
        slot_name: Option<String>,
    ) -> Result<SaveSlotMeta, IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::ImportSaveBytes {
                bytes,
                slot_name,
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn set_saves_dir(&self, dir: PathBuf) -> Result<(), IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::SetSavesDir {
                dir,
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }

    pub fn generate_bug_report(&self, inputs: BugReportInputs) -> Result<BugReportResult, IoError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(IoRequest::GenerateBugReport {
                inputs,
                reply: reply_tx,
            })
            .map_err(|_| IoError::Disconnected)?;
        reply_rx.recv().map_err(|_| IoError::Disconnected)?
    }
}

fn format_date(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

fn extract_club_name(state: &SimState) -> String {
    let Some(coach_id) = state.world.tecnico_do_usuario() else {
        return String::new();
    };
    state
        .world
        .clubes
        .iter()
        .find(|(_, club)| club.tecnico == coach_id)
        .and_then(|(_, club)| state.world.nomes.get(club.nome).ok())
        .map(str::to_owned)
        .unwrap_or_default()
}

#[allow(clippy::disallowed_types, clippy::disallowed_methods)] // host desktop grava carimbo de horario real em metadados de arquivo
fn now_iso_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_secs_iso(secs)
}

fn format_unix_secs_iso(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}

pub(crate) fn format_unix_secs_compact(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}{month:02}{day:02}-{hour:02}{min:02}{sec:02}")
}

/// Converte dias desde 1970-01-01 em (ano, mes, dia) no calendario gregoriano.
fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32)
}

/// Valida identificador de slot impedindo path traversal ou caracteres invalidos.
pub fn validate_slot_id(id: &str) -> Result<(), IoError> {
    if id.is_empty()
        || id.len() > 128
        || id.starts_with('.')
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(IoError::InvalidSlotId(id.to_owned()));
    }
    Ok(())
}

/// Le um arquivo `.uaifoot` com teto rigido (`LIMITE_DESCOMPRIMIDO`) para evitar
/// OOM ao abrir entradas nao confiaveis muito grandes.
pub(crate) fn read_bounded_save_file(path: &Path) -> Result<Vec<u8>, IoError> {
    let file = File::open(path)?;
    let limit = LIMITE_DESCOMPRIMIDO.saturating_add(1);
    let mut buf = Vec::new();
    file.take(limit).read_to_end(&mut buf)?;
    let len = buf.len() as u64;
    if len > LIMITE_DESCOMPRIMIDO {
        return Err(IoError::Save(SaveError::LimiteExcedido {
            declarado: len,
            limite: LIMITE_DESCOMPRIMIDO,
        }));
    }
    Ok(buf)
}

fn sanitize_slot_id(raw_name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in raw_name.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() || lower == '_' {
            out.push(lower);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
        if out.len() >= 64 {
            break;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "carreira".to_owned()
    } else {
        out
    }
}

pub(crate) fn slot_file_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.{SAVE_EXT}"))
}

fn meta_file_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}{META_SUFFIX}"))
}

/// Gravacao atomica: escreve em temporario na mesma pasta, chama `sync_all` e
/// aplica `rename`. Se o `rename` falhar, remove o temporario.
pub(crate) fn write_atomic(
    target: &Path,
    bytes: &[u8],
    counter: &mut u64,
) -> Result<(), std::io::Error> {
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    *counter = counter.wrapping_add(1);
    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("save");
    let tmp_name = format!(".{file_name}.tmp-{}-{}", std::process::id(), *counter);
    let tmp_path = target.with_file_name(tmp_name);
    let write_res = (|| -> Result<(), std::io::Error> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    #[cfg(unix)]
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
        && let Ok(dir_file) = File::open(parent)
    {
        let _ = dir_file.sync_all();
    }
    Ok(())
}

struct SlotWriteParams<'a> {
    id: &'a str,
    display_name: &'a str,
    encoded_bytes: &'a [u8],
    club_name: String,
    game_date: String,
    app_version: String,
    pack_id: String,
    format_version: u32,
    is_autosave: bool,
}

fn write_slot_files(
    dir: &Path,
    params: SlotWriteParams<'_>,
    tmp_counter: &mut u64,
) -> Result<SaveSlotMeta, IoError> {
    validate_slot_id(params.id)?;
    let updated_at_iso = now_iso_utc();

    let sidecar = SlotSidecarMeta {
        name: params.display_name.to_owned(),
        club_name: params.club_name.clone(),
        game_date: params.game_date.clone(),
        app_version: params.app_version.clone(),
        pack_id: params.pack_id.clone(),
        format_version: params.format_version,
        is_autosave: params.is_autosave,
        updated_at_iso: updated_at_iso.clone(),
    };
    let meta_bytes = serde_json::to_vec(&sidecar)?;
    let meta_path = meta_file_path(dir, params.id);
    write_atomic(&meta_path, &meta_bytes, tmp_counter)?;

    let save_path = slot_file_path(dir, params.id);
    write_atomic(&save_path, params.encoded_bytes, tmp_counter)?;

    Ok(SaveSlotMeta {
        id: params.id.to_owned(),
        name: params.display_name.to_owned(),
        club_name: params.club_name,
        game_date: params.game_date,
        app_version: params.app_version,
        pack_id: params.pack_id,
        format_version: params.format_version,
        is_autosave: params.is_autosave,
        updated_at_iso,
        status: SaveSlotStatus::Ok,
    })
}

fn write_named_slot(
    dir: &Path,
    raw_name: &str,
    snapshot: SaveSnapshot,
    is_autosave: bool,
    tmp_counter: &mut u64,
) -> Result<SaveSlotMeta, IoError> {
    let trimmed = raw_name.trim();
    let display_name = if trimmed.is_empty() {
        "Carreira".to_owned()
    } else {
        trimmed.to_owned()
    };
    let raw_id = sanitize_slot_id(&display_name);
    let id = if !is_autosave && raw_id.starts_with(AUTOSAVE_PREFIX) {
        format!("slot-{raw_id}")
    } else {
        raw_id
    };

    // Compressao e hash blake3 acontecem aqui na `io_thread`, fora da `engine_thread`.
    let mut save_file = SaveFile::new(snapshot.state, &snapshot.app_version)?;
    save_file.log = snapshot.log;
    let encoded = encode(&save_file)?;

    write_slot_files(
        dir,
        SlotWriteParams {
            id: &id,
            display_name: &display_name,
            encoded_bytes: &encoded,
            club_name: snapshot.club_name,
            game_date: snapshot.game_date,
            app_version: save_file.header.app_version,
            pack_id: save_file.header.pack_id,
            format_version: save_file.header.format_version,
            is_autosave,
        },
        tmp_counter,
    )
}

fn parse_autosave_seq(id: &str) -> Option<u64> {
    id.strip_prefix(AUTOSAVE_PREFIX)?.parse::<u64>().ok()
}

pub(crate) fn list_autosave_ids_desc(dir: &Path) -> Result<Vec<(u64, String)>, IoError> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut autosaves = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some(SAVE_EXT) {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if let Some(seq) = parse_autosave_seq(stem) {
            autosaves.push((seq, stem.to_owned()));
        }
    }
    autosaves.sort_by_key(|a| std::cmp::Reverse(a.0));
    Ok(autosaves)
}

fn write_autosave_with_rotation(
    dir: &Path,
    snapshot: SaveSnapshot,
    tmp_counter: &mut u64,
) -> Result<SaveSlotMeta, IoError> {
    let existing = list_autosave_ids_desc(dir)?;
    let next_seq = existing.first().map_or(1, |(seq, _)| seq.saturating_add(1));
    let id = format!("{AUTOSAVE_PREFIX}{next_seq:06}");
    let display_name = format!("Autosave #{next_seq}");

    let mut save_file = SaveFile::new(snapshot.state, &snapshot.app_version)?;
    save_file.log = snapshot.log;
    let encoded = encode(&save_file)?;

    let meta = write_slot_files(
        dir,
        SlotWriteParams {
            id: &id,
            display_name: &display_name,
            encoded_bytes: &encoded,
            club_name: snapshot.club_name,
            game_date: snapshot.game_date,
            app_version: save_file.header.app_version,
            pack_id: save_file.header.pack_id,
            format_version: save_file.header.format_version,
            is_autosave: true,
        },
        tmp_counter,
    )?;

    // Mantem apenas os 2 ultimos autosaves, removendo os excedentes apos o novo
    // arquivo estar gravado com sucesso.
    let updated = list_autosave_ids_desc(dir)?;
    for (_, old_id) in updated.into_iter().skip(MAX_AUTOSAVES) {
        let _ = fs::remove_file(slot_file_path(dir, &old_id));
        let _ = fs::remove_file(meta_file_path(dir, &old_id));
    }

    Ok(meta)
}

fn read_header_prefix(path: &Path) -> Result<Vec<u8>, std::io::Error> {
    let file = File::open(path)?;
    let mut buf = Vec::new();
    file.take(HEADER_READ_LIMIT as u64).read_to_end(&mut buf)?;
    Ok(buf)
}

fn read_sidecar(dir: &Path, id: &str) -> Option<SlotSidecarMeta> {
    let raw = fs::read(meta_file_path(dir, id)).ok()?;
    serde_json::from_slice(&raw).ok()
}

fn file_mtime_iso(path: &Path) -> String {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| format_unix_secs_iso(d.as_secs()))
        .unwrap_or_default()
}

fn list_saves_in_dir(dir: &Path) -> Result<Vec<SaveSlotMeta>, IoError> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut slots = Vec::new();
    for entry in fs::read_dir(dir)? {
        let Ok(entry) = entry else {
            continue;
        };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if file_name.starts_with('.') {
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some(SAVE_EXT) {
            continue;
        }
        let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if validate_slot_id(id).is_err() {
            continue;
        }

        let sidecar = read_sidecar(dir, id);
        let is_autosave = sidecar
            .as_ref()
            .map(|s| s.is_autosave)
            .unwrap_or_else(|| parse_autosave_seq(id).is_some());
        let name = sidecar
            .as_ref()
            .map(|s| s.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| id.to_owned());
        let club_name = sidecar
            .as_ref()
            .map(|s| s.club_name.clone())
            .unwrap_or_default();
        let game_date = sidecar
            .as_ref()
            .map(|s| s.game_date.clone())
            .unwrap_or_default();
        let updated_at_iso = sidecar
            .as_ref()
            .map(|s| s.updated_at_iso.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| file_mtime_iso(&path));

        // Le apenas o cabecalho `SaveHeader` sem descomprimir o `SimState`.
        let header_result = read_header_prefix(&path)
            .map_err(IoError::Io)
            .and_then(|prefix| decode_header(&prefix).map_err(IoError::Save));

        let meta = match header_result {
            Ok(header) => SaveSlotMeta {
                id: id.to_owned(),
                name,
                club_name,
                game_date,
                app_version: header.app_version,
                pack_id: header.pack_id,
                format_version: header.format_version,
                is_autosave,
                updated_at_iso,
                status: SaveSlotStatus::Ok,
            },
            Err(IoError::Save(SaveError::VersaoIncompativel { encontrada, .. })) => SaveSlotMeta {
                id: id.to_owned(),
                name,
                club_name,
                game_date,
                app_version: sidecar
                    .as_ref()
                    .map(|s| s.app_version.clone())
                    .unwrap_or_default(),
                pack_id: sidecar
                    .as_ref()
                    .map(|s| s.pack_id.clone())
                    .unwrap_or_default(),
                format_version: encontrada,
                is_autosave,
                updated_at_iso,
                status: SaveSlotStatus::IncompatibleVersion,
            },
            Err(_) => SaveSlotMeta {
                id: id.to_owned(),
                name,
                club_name,
                game_date,
                app_version: sidecar
                    .as_ref()
                    .map(|s| s.app_version.clone())
                    .unwrap_or_default(),
                pack_id: sidecar
                    .as_ref()
                    .map(|s| s.pack_id.clone())
                    .unwrap_or_default(),
                format_version: sidecar.as_ref().map_or(0, |s| s.format_version),
                is_autosave,
                updated_at_iso,
                status: SaveSlotStatus::Corrupted,
            },
        };
        slots.push(meta);
    }

    slots.sort_by(|a, b| {
        b.updated_at_iso
            .cmp(&a.updated_at_iso)
            .then_with(|| b.id.cmp(&a.id))
    });
    Ok(slots)
}

fn read_validated_slot_bytes(dir: &Path, id: &str) -> Result<Vec<u8>, IoError> {
    validate_slot_id(id)?;
    let path = slot_file_path(dir, id);
    if !path.exists() {
        return Err(IoError::SaveNotFound(id.to_owned()));
    }
    let bytes = read_bounded_save_file(&path)?;
    // Validacao completa (magic, format_version, limites, blake3, log) antes de entregar.
    let _ = decode(&bytes)?;
    Ok(bytes)
}

fn delete_slot_in_dir(dir: &Path, id: &str) -> Result<(), IoError> {
    validate_slot_id(id)?;
    let save_path = slot_file_path(dir, id);
    if !save_path.exists() {
        return Err(IoError::SaveNotFound(id.to_owned()));
    }
    fs::remove_file(&save_path)?;
    let meta_path = meta_file_path(dir, id);
    if meta_path.exists() {
        let _ = fs::remove_file(meta_path);
    }
    Ok(())
}

fn export_slot_to_path(
    dir: &Path,
    id: &str,
    dest: &Path,
    tmp_counter: &mut u64,
) -> Result<(), IoError> {
    let bytes = read_validated_slot_bytes(dir, id)?;
    write_atomic(dest, &bytes, tmp_counter)?;
    Ok(())
}

fn choose_unique_import_id(dir: &Path, base_slug: &str) -> String {
    let safe_base = if base_slug.starts_with(AUTOSAVE_PREFIX) {
        format!("importado-{base_slug}")
    } else {
        base_slug.to_owned()
    };
    if !slot_file_path(dir, &safe_base).exists() {
        return safe_base;
    }
    for n in 2_u32..10_000 {
        let candidate = format!("{safe_base}-{n}");
        if !slot_file_path(dir, &candidate).exists() {
            return candidate;
        }
    }
    format!("{safe_base}-import")
}

fn import_validated_bytes(
    dir: &Path,
    bytes: &[u8],
    requested_name: Option<&str>,
    tmp_counter: &mut u64,
) -> Result<SaveSlotMeta, IoError> {
    // Valida como entrada nao confiavel (magic, format_version, limites, blake3, coerencia)
    // ANTES de gravar na pasta de saves ou instanciar `GameSession`.
    let save = decode(bytes)?;
    let club_name = extract_club_name(&save.state);
    let game_date = format_date(save.state.world.data);
    let display_name = requested_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            if club_name.is_empty() {
                format!("Importado ({})", save.header.pack_id)
            } else {
                club_name.clone()
            }
        });
    let slug = sanitize_slot_id(&display_name);
    let id = choose_unique_import_id(dir, &slug);

    write_slot_files(
        dir,
        SlotWriteParams {
            id: &id,
            display_name: &display_name,
            encoded_bytes: bytes,
            club_name,
            game_date,
            app_version: save.header.app_version,
            pack_id: save.header.pack_id,
            format_version: save.header.format_version,
            is_autosave: false,
        },
        tmp_counter,
    )
}

/// Versao de formato esperada por este build.
pub const fn expected_format_version() -> u32 {
    FORMAT_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;
    use uaifoot_save::FORMAT_VERSION;

    const GOLDEN_LEGACY_V1: &[u8] = include_bytes!("../../../tests/golden/save-v1.uaifoot");

    fn load_current_golden() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../tests/golden/save-v{FORMAT_VERSION}.uaifoot"));
        Ok(fs::read(path)?)
    }

    fn test_temp_dir(label: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "uaifoot-io-thread-{label}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn make_sample_snapshot(seed: u64) -> Result<SaveSnapshot, Box<dyn std::error::Error>> {
        let mut save = decode(&load_current_golden()?)?;
        save.state.opcoes_fixas.pack_id = "sample-2027".to_owned();
        save.state.opcoes_fixas.seed = seed;
        save.state.world.data = Date::new(2027, 3, 15)?;
        save.log = ReplayLog::default();
        Ok(SaveSnapshot {
            state: save.state,
            log: save.log,
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            club_name: "Jatoba Rubro".to_owned(),
            game_date: "2027-03-15".to_owned(),
        })
    }

    #[test]
    fn atomic_save_writes_valid_uaifoot_without_leftover_tmp_files()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = test_temp_dir("atomic");
        let io = IoHandle::spawn(dir.clone())?;

        let meta = io.save_slot("Carreira MG".to_owned(), make_sample_snapshot(42)?)?;
        assert_eq!(meta.id, "carreira-mg");
        assert_eq!(meta.name, "Carreira MG");
        assert_eq!(meta.club_name, "Jatoba Rubro");
        assert_eq!(meta.game_date, "2027-03-15");
        assert_eq!(meta.pack_id, "sample-2027");
        assert_eq!(meta.format_version, FORMAT_VERSION);
        assert!(!meta.is_autosave);
        assert_eq!(meta.status, SaveSlotStatus::Ok);

        // Nenhum arquivo temporario deixado para tras
        for entry in fs::read_dir(&dir)? {
            let name = entry?.file_name();
            let name_str = name.to_string_lossy();
            assert!(!name_str.contains(".tmp-"), "temporario sobrou: {name_str}");
        }

        // Bytes gravados passam na validacao completa (magic + blake3 + formato)
        let bytes = io.read_slot_bytes(meta.id.clone())?;
        let decoded = decode(&bytes)?;
        assert_eq!(decoded.header.pack_id, "sample-2027");
        assert_eq!(decoded.header.seed, 42);

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn autosave_rotation_keeps_only_the_two_most_recent_autosaves()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = test_temp_dir("autosave-rot");
        let io = IoHandle::spawn(dir.clone())?;

        let a1 = io.save_autosave(make_sample_snapshot(1)?)?;
        let a2 = io.save_autosave(make_sample_snapshot(2)?)?;
        let a3 = io.save_autosave(make_sample_snapshot(3)?)?;
        let a4 = io.save_autosave(make_sample_snapshot(4)?)?;

        let listed = io.list_saves()?;
        let autosaves: Vec<&SaveSlotMeta> = listed.iter().filter(|s| s.is_autosave).collect();
        assert_eq!(autosaves.len(), MAX_AUTOSAVES);

        let ids: Vec<&str> = autosaves.iter().map(|s| s.id.as_str()).collect();
        assert!(ids.contains(&a3.id.as_str()));
        assert!(ids.contains(&a4.id.as_str()));
        assert!(!ids.contains(&a1.id.as_str()));
        assert!(!ids.contains(&a2.id.as_str()));

        // Arquivos antigos realmente removidos do disco
        assert!(!slot_file_path(&dir, &a1.id).exists());
        assert!(!slot_file_path(&dir, &a2.id).exists());
        assert!(slot_file_path(&dir, &a3.id).exists());
        assert!(slot_file_path(&dir, &a4.id).exists());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn rejects_incompatible_format_version_and_flags_in_list_without_crashing()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = test_temp_dir("incompat");
        let io = IoHandle::spawn(dir.clone())?;

        // Salva um slot valido
        let valid = io.save_slot("Valido".to_owned(), make_sample_snapshot(10)?)?;

        // Cria um arquivo .uaifoot com format_version diferente (futuro) e um legado real (v1)
        let incompatible_version = FORMAT_VERSION + 99;
        let mut future_save = decode(&load_current_golden()?)?;
        future_save.header.format_version = incompatible_version;
        let fake_bytes = encode(&future_save)?;
        fs::write(slot_file_path(&dir, "futuro"), &fake_bytes)?;
        fs::write(slot_file_path(&dir, "legado-v1"), GOLDEN_LEGACY_V1)?;

        // Cria um arquivo .uaifoot corrompido (magic invalido)
        fs::write(slot_file_path(&dir, "corrompido"), b"LIXO_NAO_UAIFOOT")?;

        // Listagem nao quebra e sinaliza cada slot corretamente
        let listed = io.list_saves()?;
        assert_eq!(listed.len(), 4);

        let ok_item = listed.iter().find(|s| s.id == valid.id);
        assert!(matches!(ok_item, Some(s) if s.status == SaveSlotStatus::Ok));

        let incompat_item = listed.iter().find(|s| s.id == "futuro");
        assert!(matches!(
            incompat_item,
            Some(s) if s.status == SaveSlotStatus::IncompatibleVersion
                && s.format_version == incompatible_version
        ));

        let legacy_item = listed.iter().find(|s| s.id == "legado-v1");
        assert!(matches!(
            legacy_item,
            Some(s) if s.status == SaveSlotStatus::IncompatibleVersion && s.format_version == 1
        ));

        let corrupted_item = listed.iter().find(|s| s.id == "corrompido");
        assert!(matches!(
            corrupted_item,
            Some(s) if s.status == SaveSlotStatus::Corrupted
        ));

        // Tentar carregar versao incompativel devolve erro tipado claro, sem panico
        let err = io.read_slot_bytes("futuro".to_owned());
        assert!(matches!(
            err,
            Err(IoError::Save(SaveError::VersaoIncompativel { encontrada, esperada }))
                if encontrada == incompatible_version && esperada == FORMAT_VERSION
        ));
        if let Err(io_err) = err {
            let structured = io_err.to_structured();
            assert_eq!(structured.code, "incompatible_version");
            assert_eq!(structured.found_version, Some(incompatible_version));
            assert_eq!(structured.expected_version, Some(FORMAT_VERSION));
        }

        // Importar bytes com versao incompativel tambem e recusado
        let import_err = io.import_save_bytes(fake_bytes, Some("Futuro".to_owned()));
        assert!(matches!(
            import_err,
            Err(IoError::Save(SaveError::VersaoIncompativel { .. }))
        ));

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn import_rejects_tampered_checksum_and_truncated_files()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = test_temp_dir("tampered");
        let io = IoHandle::spawn(dir.clone())?;

        let saved = io.save_slot("Original".to_owned(), make_sample_snapshot(77)?)?;
        let valid_bytes = io.read_slot_bytes(saved.id)?;

        // Truncado -> exatamente SaveError::Truncado
        let trunc_err = io.import_save_bytes(valid_bytes[..4].to_vec(), None);
        assert!(matches!(trunc_err, Err(IoError::Save(SaveError::Truncado))));

        // Checksum divergente -> exatamente SaveError::HashDivergente
        let mut tampered_save = decode(&valid_bytes)?;
        tampered_save.header.content_hash[0] ^= 0xFF;
        let bad_hash_bytes = encode(&tampered_save)?;
        let tampered_err = io.import_save_bytes(bad_hash_bytes, None);
        assert!(matches!(
            tampered_err,
            Err(IoError::Save(SaveError::HashDivergente))
        ));

        // Apenas o slot original existe (nenhum importado invalido foi gravado)
        assert_eq!(io.list_saves()?.len(), 1);

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn ipc_error_serializes_camel_case_json_for_all_codes() -> Result<(), Box<dyn std::error::Error>>
    {
        let incompat = IoError::Save(SaveError::VersaoIncompativel {
            encontrada: 99,
            esperada: FORMAT_VERSION,
        });
        let parsed_incompat: serde_json::Value = serde_json::from_str(&incompat.to_ipc_string())?;
        assert_eq!(parsed_incompat["code"], "incompatible_version");
        assert_eq!(parsed_incompat["foundVersion"], 99);
        assert_eq!(parsed_incompat["expectedVersion"], FORMAT_VERSION);
        assert!(parsed_incompat["message"].is_string());

        let cases: Vec<(IoError, &str)> = vec![
            (IoError::Save(SaveError::MagicInvalido), "invalid_magic"),
            (IoError::Save(SaveError::HashDivergente), "hash_mismatch"),
            (IoError::Save(SaveError::Truncado), "truncated"),
            (
                IoError::Save(SaveError::LimiteExcedido {
                    declarado: 10,
                    limite: 5,
                }),
                "limit_exceeded",
            ),
            (
                IoError::Save(SaveError::Decodificacao("bad".to_owned())),
                "corrupted",
            ),
            (IoError::SaveNotFound("x".to_owned()), "not_found"),
            (IoError::InvalidSlotId("../x".to_owned()), "invalid_slot"),
            (IoError::Io(std::io::Error::other("disk full")), "io_error"),
            (IoError::Disconnected, "internal"),
        ];

        for (err, expected_code) in cases {
            let parsed: serde_json::Value = serde_json::from_str(&err.to_ipc_string())?;
            assert_eq!(parsed["code"], expected_code);
            assert!(parsed.get("foundVersion").is_none());
            assert!(parsed.get("expectedVersion").is_none());
            assert!(parsed["message"].is_string());
        }
        Ok(())
    }

    #[test]
    fn manual_and_imported_autosave_prefix_are_protected_and_collisions_deduplicate()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = test_temp_dir("prefix-dedup");
        let io = IoHandle::spawn(dir.clone())?;

        // Slot manual com nome iniciando por "autosave-" recebe prefixo "slot-"
        let manual = io.save_slot("autosave-1".to_owned(), make_sample_snapshot(1)?)?;
        assert_eq!(manual.id, "slot-autosave-1");
        assert!(!manual.is_autosave);

        // Exporta com nome "autosave-9.uaifoot" e importa duas vezes com slot_name = None
        let export_path = dir.join("ext").join("autosave-9.uaifoot");
        io.export_save_to_path(manual.id.clone(), export_path.clone())?;

        let imp1 = io.import_save_from_path(export_path.clone(), None)?;
        let imp2 = io.import_save_from_path(export_path, None)?;
        assert_eq!(imp1.id, "importado-autosave-9");
        assert_eq!(imp2.id, "importado-autosave-9-2");
        assert!(!imp1.is_autosave);
        assert!(!imp2.is_autosave);

        // Rotacao de 3 autosaves nao apaga o slot manual nem os importados
        let _ = io.save_autosave(make_sample_snapshot(10)?)?;
        let _ = io.save_autosave(make_sample_snapshot(11)?)?;
        let _ = io.save_autosave(make_sample_snapshot(12)?)?;

        let listed = io.list_saves()?;
        let ids: Vec<&str> = listed.iter().map(|s| s.id.as_str()).collect();
        assert!(ids.contains(&"slot-autosave-1"));
        assert!(ids.contains(&"importado-autosave-9"));
        assert!(ids.contains(&"importado-autosave-9-2"));
        assert_eq!(
            listed.iter().filter(|s| s.is_autosave).count(),
            MAX_AUTOSAVES
        );

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn export_import_and_delete_roundtrip_and_reject_path_traversal()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = test_temp_dir("export-import");
        let export_path = dir.join("exported").join("meu-save.uaifoot");
        let io = IoHandle::spawn(dir.clone())?;

        let saved = io.save_slot("Carreira Sul".to_owned(), make_sample_snapshot(99)?)?;
        io.export_save_to_path(saved.id.clone(), export_path.clone())?;
        assert!(export_path.exists());

        let imported =
            io.import_save_from_path(export_path.clone(), Some("Importado".to_owned()))?;
        assert_eq!(imported.name, "Importado");
        assert_eq!(imported.pack_id, "sample-2027");
        assert_eq!(io.list_saves()?.len(), 2);

        // Path traversal recusado
        assert!(matches!(
            io.delete_slot("../fora".to_owned()),
            Err(IoError::InvalidSlotId(_))
        ));

        // Exclusao valida remove o slot
        io.delete_slot(imported.id.clone())?;
        assert_eq!(io.list_saves()?.len(), 1);

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
