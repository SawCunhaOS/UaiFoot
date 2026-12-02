//! Resolucao de diretorios e configuracoes globais persistidas do host desktop.
//!
//! Usa [`directories::ProjectDirs`] como padrao de plataforma (Linux XDG /
//! Windows AppData) e grava `desktop-settings.json` de forma atomica
//! (`temporario + sync_all + rename`).

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uaifoot_engine::dto::AppSettings;

const SETTINGS_FILE_NAME: &str = "desktop-settings.json";
const MIN_FONT_SCALE: f64 = 0.85;
const MAX_FONT_SCALE: f64 = 1.35;
const MAX_THREADS: u16 = 64;

/// Configuracoes globais do aplicativo no host desktop (mesmo contrato JSON de `AppSettings`).
pub type GlobalSettings = AppSettings;

/// Erro ao validar ou persistir configuracoes globais no desktop.
#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("configuracao global invalida: {0}")]
    Invalid(String),
    #[error("erro ao serializar ou ler configuracoes globais: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("erro de disco ao gravar configuracoes globais: {0}")]
    Io(#[from] std::io::Error),
    #[error("estado interno de configuracoes indisponivel")]
    LockPoisoned,
}

/// Configuracoes especificas do host desktop persistidas na pasta de config.
/// Mantida para compatibilidade com a resolucao inicial da pasta de saves.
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

/// Valida e normaliza `GlobalSettings` antes de gravar em disco.
pub fn validate_global_settings(mut next: GlobalSettings) -> Result<GlobalSettings, SettingsError> {
    let language = next.language.trim();
    if language.is_empty() {
        return Err(SettingsError::Invalid(
            "idioma nao pode ser vazio".to_owned(),
        ));
    }
    if language != "pt-BR" {
        return Err(SettingsError::Invalid(format!(
            "idioma nao suportado: `{language}`"
        )));
    }
    next.language = language.to_owned();

    if !next.font_scale.is_finite()
        || next.font_scale < MIN_FONT_SCALE
        || next.font_scale > MAX_FONT_SCALE
    {
        return Err(SettingsError::Invalid(format!(
            "escala de fonte fora da faixa ({MIN_FONT_SCALE}..={MAX_FONT_SCALE}): {}",
            next.font_scale
        )));
    }

    if !matches!(next.live_speed, 1 | 2 | 4) {
        return Err(SettingsError::Invalid(format!(
            "velocidade da rodada ao vivo invalida: {} (esperado 1, 2 ou 4)",
            next.live_speed
        )));
    }

    if let Some(threads) = next.threads
        && !(1..=MAX_THREADS).contains(&threads)
    {
        return Err(SettingsError::Invalid(format!(
            "numero de threads fora da faixa (1..={MAX_THREADS}): {threads}"
        )));
    }

    if let Some(dir) = next.saves_dir.take() {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            if !Path::new(trimmed).is_absolute() {
                return Err(SettingsError::Invalid(format!(
                    "pasta de saves deve ser um caminho absoluto: `{trimmed}`"
                )));
            }
            next.saves_dir = Some(trimmed.to_owned());
        }
    }

    Ok(next)
}

/// Carrega `GlobalSettings` de `config_dir` (retorna padrao se ausente ou invalido).
pub fn load_global_settings(config_dir: &Path) -> GlobalSettings {
    let path = config_dir.join(SETTINGS_FILE_NAME);
    let Ok(raw) = fs::read_to_string(&path) else {
        return GlobalSettings::default();
    };
    let parsed = serde_json::from_str::<GlobalSettings>(&raw)
        .map_err(|e| e.to_string())
        .and_then(|p| validate_global_settings(p).map_err(|e| e.to_string()));
    match parsed {
        Ok(settings) => settings,
        Err(motivo) => {
            let bak = config_dir.join(format!("{SETTINGS_FILE_NAME}.bak"));
            let movido = fs::rename(&path, &bak).is_ok();
            // ponytail: stderr basta; sem crate de log no host
            #[allow(clippy::print_stderr)] // borda imperativa do host desktop
            {
                eprintln!(
                    "uaifoot: configuracoes globais invalidas ({motivo}); usando padroes{}",
                    if movido {
                        " e guardando o arquivo em .bak"
                    } else {
                        ""
                    }
                );
            }
            GlobalSettings::default()
        }
    }
}

/// Grava `GlobalSettings` atomicamente em `config_dir/desktop-settings.json`
/// (`temporario + sync_all + rename`).
pub fn save_global_settings(
    config_dir: &Path,
    settings: &GlobalSettings,
) -> Result<GlobalSettings, SettingsError> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

    let normalized = validate_global_settings(settings.clone())?;
    fs::create_dir_all(config_dir)?;

    let payload = serde_json::to_vec_pretty(&normalized)?;
    let target = config_dir.join(SETTINGS_FILE_NAME);
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = config_dir.join(format!(
        "{SETTINGS_FILE_NAME}.tmp.{}.{seq}",
        std::process::id()
    ));

    let write_res = (|| -> Result<(), std::io::Error> {
        let mut file = File::create(&tmp)?;
        file.write_all(&payload)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(SettingsError::Io(err));
    }

    if let Err(err) = fs::rename(&tmp, &target) {
        let _ = fs::remove_file(&tmp);
        return Err(SettingsError::Io(err));
    }

    Ok(normalized)
}

/// Estado compartilhado de `GlobalSettings` gerenciado pelo host desktop Tauri.
#[allow(clippy::disallowed_types)] // configuracao do host desktop fora do nucleo deterministico
#[derive(Clone)]
pub struct SettingsStore {
    config_dir: PathBuf,
    current: Arc<Mutex<GlobalSettings>>,
}

#[allow(clippy::disallowed_types)] // configuracao do host desktop fora do nucleo deterministico
impl SettingsStore {
    /// Abre o store carregando o arquivo atual de `config_dir` (ou padroes).
    pub fn open(config_dir: PathBuf) -> Self {
        let initial = load_global_settings(&config_dir);
        Self {
            config_dir,
            current: Arc::new(Mutex::new(initial)),
        }
    }

    /// Abre o store usando o diretorio padrao da plataforma.
    pub fn open_default() -> Self {
        Self::open(default_config_dir())
    }

    /// Serializa as configuracoes globais atuais em JSON `camelCase`.
    pub fn get_json(&self) -> Result<String, SettingsError> {
        let guard = self
            .current
            .lock()
            .map_err(|_| SettingsError::LockPoisoned)?;
        serde_json::to_string(&*guard).map_err(SettingsError::Serialization)
    }

    /// Valida, grava atomicamente em disco e atualiza o estado em memoria.
    pub fn set_json(&self, next_json: &str) -> Result<GlobalSettings, SettingsError> {
        let parsed: GlobalSettings = serde_json::from_str(next_json)?;
        // o lock cobre disco + memoria: sem janela de divergencia entre threads
        let mut guard = self
            .current
            .lock()
            .map_err(|_| SettingsError::LockPoisoned)?;
        let saved = save_global_settings(&self.config_dir, &parsed)?;
        *guard = saved.clone();
        Ok(saved)
    }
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

fn resolve_saves_dir_with_env(
    env_override: Option<std::ffi::OsString>,
    fallback: impl FnOnce() -> PathBuf,
) -> PathBuf {
    if let Some(dir) = env_override
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    fallback()
}

/// Atalho que prioriza `UAIFOOT_SAVES_DIR` (quando nao vazio) e, na ausencia,
/// carrega `desktop-settings.json` do diretorio padrao e resolve a pasta de saves.
pub fn resolve_default_or_configured_saves_dir() -> PathBuf {
    resolve_saves_dir_with_env(std::env::var_os("UAIFOOT_SAVES_DIR"), || {
        let config_dir = default_config_dir();
        let settings = load_desktop_settings(&config_dir);
        resolve_saves_dir(&settings)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uaifoot_engine::dto::ThemePreference;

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
    fn arquivo_corrompido_vira_bak_e_usa_padroes() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_config_dir("bak");
        fs::create_dir_all(&dir)?;
        let bak = dir.join(format!("{SETTINGS_FILE_NAME}.bak"));
        fs::write(&bak, "antigo")?;
        for ruim in [
            "{invalido",
            r#"{"language":"pt-BR","theme":"dark","fontScale":9.0,"liveSpeed":1}"#,
        ] {
            fs::write(dir.join(SETTINGS_FILE_NAME), ruim)?;
            assert_eq!(load_global_settings(&dir), GlobalSettings::default());
            assert!(!dir.join(SETTINGS_FILE_NAME).exists());
            assert_eq!(fs::read_to_string(&bak)?, ruim);
        }
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn valida_threads_e_pasta_absoluta() {
        let base = GlobalSettings::default();
        for threads in [0, 65] {
            let r = validate_global_settings(GlobalSettings {
                threads: Some(threads),
                ..base.clone()
            });
            assert!(matches!(r, Err(SettingsError::Invalid(_))), "{threads}");
        }
        let ok = validate_global_settings(GlobalSettings {
            threads: Some(64),
            ..base.clone()
        });
        assert!(ok.is_ok());
        let rel = validate_global_settings(GlobalSettings {
            saves_dir: Some("relativo/saves".to_owned()),
            ..base
        });
        assert!(matches!(rel, Err(SettingsError::Invalid(_))));
    }

    #[test]
    fn set_json_concorrente_deixa_disco_igual_a_memoria() -> Result<(), Box<dyn std::error::Error>>
    {
        let dir = temp_config_dir("conc");
        let store = SettingsStore::open(dir.clone());
        std::thread::scope(|sc| -> Result<(), Box<dyn std::error::Error>> {
            let handles: Vec<_> = (1..=8u16)
                .map(|n| {
                    let store = &store;
                    sc.spawn(move || -> Result<(), SettingsError> {
                        for _ in 0..20 {
                            let json = format!(
                                r#"{{"language":"pt-BR","theme":"dark","fontScale":1.0,"liveSpeed":1,"threads":{n}}}"#
                            );
                            store.set_json(&json)?;
                        }
                        Ok(())
                    })
                })
                .collect();
            for h in handles {
                h.join().map_err(|_| "thread panicou")??;
            }
            Ok(())
        })?;
        let em_memoria: GlobalSettings = serde_json::from_str(&store.get_json()?)?;
        assert_eq!(load_global_settings(&dir), em_memoria);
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

    #[test]
    fn global_settings_atomic_save_load_and_validation() -> Result<(), Box<dyn std::error::Error>> {
        let dir = temp_config_dir("global-atomic");

        // Arquivo ausente -> padrao
        let initial = load_global_settings(&dir);
        assert_eq!(initial, GlobalSettings::default());

        let custom_dir = dir.join("meus-saves").to_string_lossy().into_owned();
        let next = GlobalSettings {
            language: "pt-BR".to_owned(),
            theme: ThemePreference::Light,
            font_scale: 1.125,
            live_speed: 4,
            threads: Some(6),
            saves_dir: Some(custom_dir.clone()),
        };

        let saved = save_global_settings(&dir, &next)?;
        assert_eq!(saved, next);

        // Nenhum arquivo temporario deixado para tras
        let leftovers: Vec<_> = fs::read_dir(&dir)?
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
            .collect();
        assert!(leftovers.is_empty());

        // Recarrega do disco e verifica integridade e compatibilidade com DesktopSettings
        let reloaded = load_global_settings(&dir);
        assert_eq!(reloaded, next);
        let desktop = load_desktop_settings(&dir);
        assert_eq!(desktop.saves_dir, Some(PathBuf::from(&custom_dir)));

        // Store persiste e recarrega via JSON
        let store = SettingsStore::open(dir.clone());
        let raw = store.get_json()?;
        let parsed: GlobalSettings = serde_json::from_str(&raw)?;
        assert_eq!(parsed, next);

        // Valores invalidos sao recusados sem sobrescrever o arquivo existente
        let bad_speed =
            store.set_json(r#"{"language":"pt-BR","theme":"dark","fontScale":1.0,"liveSpeed":3}"#);
        assert!(matches!(bad_speed, Err(SettingsError::Invalid(_))));
        let bad_threads = store.set_json(
            r#"{"language":"pt-BR","theme":"dark","fontScale":1.0,"liveSpeed":1,"threads":0}"#,
        );
        assert!(matches!(bad_threads, Err(SettingsError::Invalid(_))));
        let bad_scale =
            store.set_json(r#"{"language":"pt-BR","theme":"dark","fontScale":2.5,"liveSpeed":1}"#);
        assert!(matches!(bad_scale, Err(SettingsError::Invalid(_))));
        assert_eq!(load_global_settings(&dir), next);

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn resolve_saves_dir_prioriza_uaifoot_saves_dir_nao_vazio() {
        let fallback = PathBuf::from("/fallback/saves");
        let custom = resolve_saves_dir_with_env(
            Some(std::ffi::OsString::from("/isolated/e2e-saves")),
            || fallback.clone(),
        );
        assert_eq!(custom, PathBuf::from("/isolated/e2e-saves"));

        let empty_env =
            resolve_saves_dir_with_env(Some(std::ffi::OsString::new()), || fallback.clone());
        assert_eq!(empty_env, fallback);

        let no_env = resolve_saves_dir_with_env(None, || fallback.clone());
        assert_eq!(no_env, fallback);
    }
}
