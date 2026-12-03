//! Comandos Tauri expostos ao `TauriClient` em `app/ui`.
//!
//! Todos os comandos sao `async` e descarregam a espera em `EngineHandle` e
//! `IoHandle` via `tauri::async_runtime::spawn_blocking` para nunca travar a
//! thread de UI.

use std::path::PathBuf;

use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, FilePath};
use uaifoot_engine::CalendarRequest;
use uaifoot_engine::dto::ViewKey;

use crate::bug_report::BugReportInputs;
use crate::engine_thread::{EngineHandle, EngineThreadError};
use crate::io_thread::{IoError, IoHandle, validate_slot_id};
use crate::settings::SettingsStore;

async fn run_engine<T, F>(engine: State<'_, EngineHandle>, op: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(EngineHandle) -> Result<T, EngineThreadError> + Send + 'static,
{
    let handle = engine.inner().clone();
    tauri::async_runtime::spawn_blocking(move || op(handle))
        .await
        .map_err(|e| {
            tracing::error!(erro = %e, "falha ao executar comando do motor");
            format!("falha ao executar comando do motor: {e}")
        })?
        .map_err(|e| {
            tracing::error!(erro = %e, "erro tratado do motor");
            e.to_ipc_string()
        })
}

async fn run_io<T, F>(io: State<'_, IoHandle>, op: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(IoHandle) -> Result<T, IoError> + Send + 'static,
{
    let handle = io.inner().clone();
    tauri::async_runtime::spawn_blocking(move || op(handle))
        .await
        .map_err(|e| format!("falha ao executar operacao de disco: {e}"))?
        .map_err(|e| e.to_ipc_string())
}

fn file_path_to_pathbuf(fp: FilePath) -> Result<PathBuf, String> {
    fp.into_path()
        .map_err(|e| format!("caminho de arquivo invalido selecionado no dialogo: {e}"))
}

#[tauri::command]
pub async fn app_info_json(engine: State<'_, EngineHandle>) -> Result<String, String> {
    run_engine(engine, |h| h.app_info_json()).await
}

#[tauri::command]
pub async fn view_json(engine: State<'_, EngineHandle>, key: ViewKey) -> Result<String, String> {
    run_engine(engine, move |h| h.view_json(key)).await
}

#[tauri::command]
pub async fn calendar_json(
    engine: State<'_, EngineHandle>,
    request: CalendarRequest,
) -> Result<String, String> {
    run_engine(engine, move |h| h.calendar_json(request)).await
}

#[tauri::command]
pub async fn player_json(
    engine: State<'_, EngineHandle>,
    player_id: u32,
) -> Result<String, String> {
    run_engine(engine, move |h| h.player_json(player_id)).await
}

/// Le `<dir de packs>/<pack_id>.uaipack` (`UAIFOOT_PACKS_DIR` ou `./packs`).
/// O `pack_id` e so um nome de arquivo: separadores e `..` sao recusados.
fn read_pack(pack_id: &str) -> Result<Vec<u8>, EngineThreadError> {
    let dir =
        std::env::var_os("UAIFOOT_PACKS_DIR").map_or_else(|| PathBuf::from("packs"), PathBuf::from);
    read_pack_in(&dir, pack_id)
}

fn read_pack_in(dir: &std::path::Path, pack_id: &str) -> Result<Vec<u8>, EngineThreadError> {
    let unavailable = || EngineThreadError::PackUnavailable(pack_id.to_owned());
    let nome_valido = !pack_id.is_empty()
        && pack_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !pack_id.contains("..");
    if !nome_valido {
        return Err(unavailable());
    }
    std::fs::read(dir.join(format!("{pack_id}.uaipack"))).map_err(|_| unavailable())
}

/// Extrai o `packId` do JSON do pedido sem depender do restante do contrato.
fn pack_id_of(req_json: &str) -> Result<String, EngineThreadError> {
    let v: serde_json::Value = serde_json::from_str(req_json)?;
    Ok(v["packId"].as_str().unwrap_or_default().to_owned())
}

#[tauri::command]
pub async fn new_game_json(
    engine: State<'_, EngineHandle>,
    req_json: String,
) -> Result<(), String> {
    run_engine(engine, move |h| {
        let pack = read_pack(&pack_id_of(&req_json)?)?;
        h.new_game_json(req_json, pack)
    })
    .await
}

#[tauri::command]
pub async fn preview_new_game_json(
    engine: State<'_, EngineHandle>,
    req_json: String,
) -> Result<String, String> {
    run_engine(engine, move |h| {
        let pack = read_pack(&pack_id_of(&req_json)?)?;
        h.preview_new_game_json(req_json, pack)
    })
    .await
}

#[tauri::command]
pub async fn send_command_json(
    engine: State<'_, EngineHandle>,
    cmd_json: String,
) -> Result<(), String> {
    run_engine(engine, move |h| h.send_command_json(cmd_json)).await
}

/// Roda um dia (`engine::run_until`) na `engine_thread` e devolve o `AdvanceStepDto`.
/// A UI chama uma vez por dia: entre as chamadas ela pode cancelar.
#[tauri::command]
pub async fn advance_step_json(engine: State<'_, EngineHandle>) -> Result<String, String> {
    run_engine(engine, |h| h.advance_step_json()).await
}

/// Um passo da rodada ao vivo (`MatchStepUntilDto` em JSON).
#[tauri::command]
pub async fn match_step_json(
    engine: State<'_, EngineHandle>,
    until_json: String,
) -> Result<String, String> {
    run_engine(engine, move |h| h.match_step_json(until_json)).await
}

/// Lista todos os slots de save lendo apenas os cabecalhos `SaveHeader` na `io_thread`.
#[tauri::command]
pub async fn list_saves(io: State<'_, IoHandle>) -> Result<String, String> {
    run_io(io, |h| {
        let slots = h.list_saves()?;
        serde_json::to_string(&slots).map_err(IoError::Serialization)
    })
    .await
}

/// Alias legado mantido para compatibilidade com a Story 6.1.
#[tauri::command]
pub async fn saves_list_json(io: State<'_, IoHandle>) -> Result<String, String> {
    list_saves(io).await
}

/// Clona o estado na `engine_thread` e comprime/grava atomicamente na `io_thread`.
#[tauri::command]
pub async fn save_slot(
    engine: State<'_, EngineHandle>,
    io: State<'_, IoHandle>,
    name: String,
) -> Result<String, String> {
    let engine_handle = engine.inner().clone();
    let io_handle = io.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let snapshot = engine_handle.snapshot_for_save().map_err(|e| {
            tracing::error!(erro = %e, "erro ao obter snapshot para salvar slot");
            e.to_ipc_string()
        })?;
        let meta = io_handle
            .save_slot(name, snapshot)
            .map_err(|e| e.to_ipc_string())?;
        serde_json::to_string(&meta).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("falha ao salvar carreira: {e}"))?
}

/// Zera o contador na `engine_thread` e grava o autosave (rotacao dos 2 ultimos) na `io_thread`.
#[tauri::command]
pub async fn save_autosave(
    engine: State<'_, EngineHandle>,
    io: State<'_, IoHandle>,
) -> Result<String, String> {
    let engine_handle = engine.inner().clone();
    let io_handle = io.inner().clone();
    tauri::async_runtime::spawn_blocking(move || autosave_with(&engine_handle, &io_handle))
        .await
        .map_err(|e| format!("falha ao gravar autosave: {e}"))?
}

fn autosave_with(engine: &EngineHandle, io: &IoHandle) -> Result<String, String> {
    let snapshot = engine.snapshot_for_autosave().map_err(|e| {
        tracing::error!(erro = %e, "erro ao obter snapshot para autosave");
        e.to_ipc_string()
    })?;
    let meta = io.save_autosave(snapshot).map_err(|e| e.to_ipc_string())?;
    serde_json::to_string(&meta).map_err(|e| e.to_string())
}

/// Le e valida bytes do slot na `io_thread` antes de substituir a sessao na `engine_thread`.
#[tauri::command]
pub async fn load_slot(
    engine: State<'_, EngineHandle>,
    io: State<'_, IoHandle>,
    id: String,
) -> Result<(), String> {
    let engine_handle = engine.inner().clone();
    let io_handle = io.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let bytes = io_handle
            .read_slot_bytes(id)
            .map_err(|e| e.to_ipc_string())?;
        engine_handle.load_session_bytes(bytes).map_err(|e| {
            tracing::error!(erro = %e, "erro ao carregar sessao do save");
            e.to_ipc_string()
        })
    })
    .await
    .map_err(|e| format!("falha ao carregar carreira: {e}"))?
}

/// Alias legado mantido para compatibilidade com a Story 6.1.
#[tauri::command]
pub async fn saves_load(
    engine: State<'_, EngineHandle>,
    io: State<'_, IoHandle>,
    id: String,
) -> Result<(), String> {
    load_slot(engine, io, id).await
}

/// Exclui um slot na `io_thread`. A UI exige confirmacao explicita antes de chamar.
#[tauri::command]
pub async fn delete_slot(io: State<'_, IoHandle>, id: String) -> Result<(), String> {
    run_io(io, move |h| h.delete_slot(id)).await
}

/// Exporta um slot `.uaifoot` usando dialogo nativo de arquivo.
/// Valida `id` antes de abrir o dialogo. Retorna o caminho gravado ou `None`
/// se o usuario cancelou o dialogo.
#[tauri::command]
pub async fn export_save(
    app: AppHandle,
    io: State<'_, IoHandle>,
    id: String,
) -> Result<Option<String>, String> {
    validate_slot_id(&id).map_err(|e| e.to_ipc_string())?;
    let io_handle = io.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<Option<String>, String> {
        let default_name = format!("{id}.uaifoot");
        let picked = app
            .dialog()
            .file()
            .add_filter("Save UaiFoot", &["uaifoot"])
            .set_file_name(default_name)
            .blocking_save_file();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let target = file_path_to_pathbuf(fp)?;
        io_handle
            .export_save_to_path(id, target.clone())
            .map_err(|e| e.to_ipc_string())?;
        Ok(Some(target.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| format!("falha ao exportar save: {e}"))?
}

/// Importa um arquivo `.uaifoot` como entrada nao confiavel usando dialogo nativo.
/// Retorna JSON de `SaveSlotMeta` ou `None` se o usuario cancelou o dialogo.
#[tauri::command]
pub async fn import_save(
    app: AppHandle,
    io: State<'_, IoHandle>,
    slot_name: Option<String>,
) -> Result<Option<String>, String> {
    let io_handle = io.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<Option<String>, String> {
        let picked = app
            .dialog()
            .file()
            .add_filter("Save UaiFoot", &["uaifoot"])
            .blocking_pick_file();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let source = file_path_to_pathbuf(fp)?;
        let meta = io_handle
            .import_save_from_path(source, slot_name)
            .map_err(|e| e.to_ipc_string())?;
        let json = serde_json::to_string(&meta).map_err(|e| e.to_string())?;
        Ok(Some(json))
    })
    .await
    .map_err(|e| format!("falha ao importar save: {e}"))?
}

/// Retorna os bytes validados de um slot (contrato compartilhado com a web).
#[tauri::command]
pub async fn saves_export_bytes(io: State<'_, IoHandle>, id: String) -> Result<Vec<u8>, String> {
    run_io(io, move |h| h.read_slot_bytes(id)).await
}

#[tauri::command]
pub async fn settings_get_json(settings: State<'_, SettingsStore>) -> Result<String, String> {
    let store = settings.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.get_json())
        .await
        .map_err(|e| format!("falha ao ler configuracoes globais: {e}"))?
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn settings_set_json(
    settings: State<'_, SettingsStore>,
    next_json: String,
) -> Result<(), String> {
    let store = settings.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.set_json(&next_json).map(|_| ()))
        .await
        .map_err(|e| format!("falha ao gravar configuracoes globais: {e}"))?
        .map_err(|e| e.to_string())
}

/// Gera o pacote `.zip` de relatorio de bug na pasta de saves via `io_thread`.
/// Inclui o ultimo autosave `.uaifoot` (se existir), o log de replay e o log `tracing` rotativo.
#[tauri::command]
pub async fn generate_bug_report(
    engine: State<'_, EngineHandle>,
    io: State<'_, IoHandle>,
    extra_logs: Option<Vec<String>>,
) -> Result<String, String> {
    let engine_handle = engine.inner().clone();
    let io_handle = io.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        let replay_json = match engine_handle.replay_log_json() {
            Ok(json) => json,
            Err(err) => {
                tracing::error!(erro = %err, "falha ao coletar replay_log_json para relatorio de bug");
                "[]".to_owned()
            }
        };
        let result = io_handle
            .generate_bug_report(BugReportInputs {
                replay_json: replay_json.into_bytes(),
                extra_logs: extra_logs.unwrap_or_default(),
            })
            .map_err(|e| {
                tracing::error!(erro = %e, "falha ao gravar relatorio de bug");
                e.to_ipc_string()
            })?;
        serde_json::to_string(&result).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("falha ao gerar relatorio de bug: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autosave_zera_o_contador_da_sessao_viva() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("uaifoot-autosave-cmd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let engine = EngineHandle::spawn()?;
        let io = IoHandle::spawn(dir.clone())?;
        engine.load_session_bytes(std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../../tests/golden/save-v{}.uaifoot",
                uaifoot_save::FORMAT_VERSION
            )),
        )?)?;
        engine.advance_step_json()?;
        let contador = |e: &EngineHandle| -> Result<u32, EngineThreadError> {
            Ok(e.snapshot_for_save()?.state.world.dias_desde_autosave)
        };
        assert!(contador(&engine)? > 0);

        let meta: serde_json::Value = serde_json::from_str(&autosave_with(&engine, &io)?)?;
        assert_eq!(meta["isAutosave"], true);
        assert_eq!(contador(&engine)?, 0);
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn read_pack_recusa_nomes_invalidos_e_arquivo_ausente() -> Result<(), Box<dyn std::error::Error>>
    {
        let dir = std::env::temp_dir().join(format!("uaifoot-packs-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("ok.uaipack"), b"bytes")?;
        assert_eq!(read_pack_in(&dir, "ok")?, b"bytes");
        for ruim in ["../x", "a/b", "", "..", "ausente"] {
            assert!(
                matches!(
                    read_pack_in(&dir, ruim),
                    Err(EngineThreadError::PackUnavailable(_))
                ),
                "{ruim:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }
}
