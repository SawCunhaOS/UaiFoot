//! Resolucao de diretorios e configuracoes persistidas do host desktop.
//!
//! Usa [`directories::ProjectDirs`] como padrao de plataforma (Linux XDG /
//! Windows AppData) e respeita uma pasta de saves configurada em
//! `desktop-settings.json`.

use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

const SETTINGS_FILE_NAME: &str = "desktop-settings.json";

/// Configuracoes especificas do host desktop persistidas na pasta de config.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopSettings {
    /// Pasta alternativa para gravar e listar saves `.uaifoot`.
    #[serde(default)]
    pub saves_dir: Option<PathBuf>,
}

/// Diretorio padrao de dados do UaiFoot segundo `directories`.
pub fn default_saves_dir() -> PathBuf {
    if let Some(dirs) = ProjectDirs::from("br", "uaifoot", "UaiFoot") {
        return dirs.data_local_dir().join("saves");
    }
    std::env::temp_dir().join("uaifoot").join("saves")
}

/// Diretorio padrao de configuracao do UaiFoot segundo `directories`.
pub fn default_config_dir() -> PathBuf {
    if let Some(dirs) = ProjectDirs::from("br", "uaifoot", "UaiFoot") {
        return dirs.config_dir().to_path_buf();
    }
    std::env::temp_dir().join("uaifoot").join("config")
}

/// Carrega configuracoes desktop de `config_dir` (ou retorna padrao se ausente/ilegivel).
pub fn load_desktop_settings(config_dir: &Path) -> DesktopSettings {
    let path = config_dir.join(SETTINGS_FILE_NAME);
    let Ok(raw) = fs::read_to_string(path) else {
        return DesktopSettings::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

/// Resolve a pasta efetiva de saves: a configurada em `settings.rs` se existir
/// e nao for vazia, ou a pasta padrao de `directories`.
pub fn resolve_saves_dir(settings: &DesktopSettings) -> PathBuf {
    if let Some(custom) = &settings.saves_dir
        && !custom.as_os_str().is_empty()
    {
        return custom.clone();
    }
    default_saves_dir()
}

/// Atalho que carrega `desktop-settings.json` do diretorio padrao e resolve a
/// pasta efetiva de saves.
pub fn resolve_default_or_configured_saves_dir() -> PathBuf {
    let config_dir = default_config_dir();
    let settings = load_desktop_settings(&config_dir);
    resolve_saves_dir(&settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_config_dir(label: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "uaifoot-settings-{label}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn load_desktop_settings_handles_missing_invalid_and_valid_files()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_config_dir("load");
        fs::create_dir_all(&dir)?;

        // Ausente -> padrao
        assert_eq!(load_desktop_settings(&dir), DesktopSettings::default());

        // JSON invalido -> padrao sem panico
        fs::write(dir.join(SETTINGS_FILE_NAME), "{invalido")?;
        assert_eq!(load_desktop_settings(&dir), DesktopSettings::default());

        // JSON valido com savesDir customizado
        let custom = dir.join("custom-saves");
        let payload = serde_json::json!({ "savesDir": custom });
        fs::write(dir.join(SETTINGS_FILE_NAME), serde_json::to_vec(&payload)?)?;
        let loaded = load_desktop_settings(&dir);
        assert_eq!(loaded.saves_dir, Some(custom));

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn resolve_saves_dir_prefers_non_empty_custom_and_falls_back_to_default() {
        let default_dir = default_saves_dir();

        assert_eq!(resolve_saves_dir(&DesktopSettings::default()), default_dir);
        assert_eq!(
            resolve_saves_dir(&DesktopSettings {
                saves_dir: Some(PathBuf::new()),
            }),
            default_dir
        );

        let custom = PathBuf::from("/tmp/uaifoot-custom-saves");
        assert_eq!(
            resolve_saves_dir(&DesktopSettings {
                saves_dir: Some(custom.clone()),
            }),
            custom
        );
    }
}
