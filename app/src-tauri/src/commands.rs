//! Comandos Tauri expostos ao `TauriClient` em `app/ui`.

use serde::Serialize;
use tauri::State;

use crate::engine_thread::EngineHandle;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppSettingsDto {
    theme: &'static str,
    font_scale: u8,
}

#[tauri::command]
pub fn app_info_json(engine: State<'_, EngineHandle>) -> Result<String, String> {
    engine.app_info_json().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn saves_list_json() -> Result<String, String> {
    serde_json::to_string(&Vec::<serde_json::Value>::new()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn settings_get_json() -> Result<String, String> {
    let dto = AppSettingsDto {
        theme: "dark",
        font_scale: 1,
    };
    serde_json::to_string(&dto).map_err(|e| e.to_string())
}
