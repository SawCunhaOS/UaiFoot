//! Host desktop Tauri 2 do UaiFoot.

pub mod commands;
pub mod engine_thread;

use engine_thread::EngineHandle;

#[allow(clippy::disallowed_types)] // macro `tauri::generate_context!` expande `HashMap` interno
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let engine = EngineHandle::spawn()?;
    tauri::Builder::default()
        .manage(engine)
        .invoke_handler(tauri::generate_handler![
            commands::app_info_json,
            commands::saves_list_json,
            commands::settings_get_json,
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}
