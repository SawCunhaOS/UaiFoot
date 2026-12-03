//! Host desktop Tauri 2 do UaiFoot.

pub mod bug_report;
pub mod commands;
pub mod engine_thread;
pub mod io_thread;
pub mod settings;

use engine_thread::EngineHandle;
use io_thread::IoHandle;
use settings::SettingsStore;

#[allow(clippy::disallowed_types)] // macro `tauri::generate_context!` expande `HashMap` interno
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let engine = EngineHandle::spawn()?;
    let settings_store = SettingsStore::open_default();
    let saves_dir = settings::resolve_default_or_configured_saves_dir();
    if let Err(err) = bug_report::init_rotating_log(&saves_dir) {
        #[allow(clippy::print_stderr)]
        {
            eprintln!("aviso: falha ao inicializar log rotativo: {err}");
        }
    }
    let io = IoHandle::spawn(saves_dir)?;

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(engine)
        .manage(io)
        .manage(settings_store)
        .invoke_handler(tauri::generate_handler![
            commands::app_info_json,
            commands::view_json,
            commands::calendar_json,
            commands::player_json,
            commands::new_game_json,
            commands::preview_new_game_json,
            commands::send_command_json,
            commands::advance_step_json,
            commands::match_step_json,
            commands::list_saves,
            commands::save_slot,
            commands::save_autosave,
            commands::load_slot,
            commands::delete_slot,
            commands::export_save,
            commands::import_save,
            commands::saves_list_json,
            commands::saves_load,
            commands::saves_export_bytes,
            commands::settings_get_json,
            commands::settings_set_json,
            commands::generate_bug_report,
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}
