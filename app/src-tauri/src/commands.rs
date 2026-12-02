//! Comandos Tauri expostos ao `TauriClient` em `app/ui`.
//!
//! Todos os comandos sao `async` e descarregam a espera em `EngineHandle` via
//! `tauri::async_runtime::spawn_blocking` para nunca travar a thread de UI.

use tauri::State;
use uaifoot_engine::dto::ViewKey;

use crate::engine_thread::{EngineHandle, EngineThreadError};

async fn run_blocking<T, F>(engine: State<'_, EngineHandle>, op: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(EngineHandle) -> Result<T, EngineThreadError> + Send + 'static,
{
    let handle = engine.inner().clone();
    tauri::async_runtime::spawn_blocking(move || op(handle))
        .await
        .map_err(|e| format!("falha ao executar comando do motor: {e}"))?
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn app_info_json(engine: State<'_, EngineHandle>) -> Result<String, String> {
    run_blocking(engine, |h| h.app_info_json()).await
}

#[tauri::command]
pub async fn view_json(engine: State<'_, EngineHandle>, key: ViewKey) -> Result<String, String> {
    run_blocking(engine, move |h| h.view_json(key)).await
}

#[tauri::command]
pub async fn new_game_json(
    engine: State<'_, EngineHandle>,
    req_json: String,
) -> Result<(), String> {
    run_blocking(engine, move |h| h.new_game_json(req_json)).await
}

#[tauri::command]
pub async fn send_command_json(
    engine: State<'_, EngineHandle>,
    cmd_json: String,
) -> Result<(), String> {
    run_blocking(engine, move |h| h.send_command_json(cmd_json)).await
}

#[tauri::command]
pub async fn saves_list_json(engine: State<'_, EngineHandle>) -> Result<String, String> {
    run_blocking(engine, |h| h.saves_list_json()).await
}

#[tauri::command]
pub async fn saves_load(engine: State<'_, EngineHandle>, id: String) -> Result<(), String> {
    run_blocking(engine, move |h| h.saves_load(id)).await
}

#[tauri::command]
pub async fn saves_export_bytes(
    engine: State<'_, EngineHandle>,
    id: String,
) -> Result<Vec<u8>, String> {
    run_blocking(engine, move |h| h.saves_export_bytes(id)).await
}

#[tauri::command]
pub async fn settings_get_json(engine: State<'_, EngineHandle>) -> Result<String, String> {
    run_blocking(engine, |h| h.settings_get_json()).await
}

#[tauri::command]
pub async fn settings_set_json(
    engine: State<'_, EngineHandle>,
    next_json: String,
) -> Result<(), String> {
    run_blocking(engine, move |h| h.settings_set_json(next_json)).await
}
