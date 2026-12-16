//! Host web (wasm): ponte single-thread sobre o motor.

pub mod log_buffer;
pub mod panic_guard;

use serde::Serialize;
use uaifoot_engine::CalendarRequest;
use uaifoot_engine::dto::{
    AppSettings, HostPlatform, MatchStepUntilDto, NewGameRequest, SaveSlotMeta, UserCommandDto,
    ViewKey, serialize_app_info, serialize_calendar, serialize_player, serialize_view,
};
use uaifoot_engine::novo_jogo::{new_game_from_request, preview_new_game};
use uaifoot_engine::{
    Date, EngineError, FORMAT_VERSION, GameSession, MAX_SAVE_BYTES, ReferenceSessionSpec,
    SaveError, SaveFile, decode_save, load as load_session, run_reference_session,
};
use wasm_bindgen::prelude::*;

pub use panic_guard::{Falha, WebError};

mod host_state {
    // host web single-thread (AD-10): o estado da sessao vive na thread do Worker
    #![allow(clippy::disallowed_types)]

    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use uaifoot_engine::GameSession;
    use uaifoot_engine::dto::AppSettings;

    #[derive(Default)]
    pub(crate) struct WebHostState {
        pub(crate) session: Option<GameSession>,
        pub(crate) settings: AppSettings,
        pub(crate) saves: BTreeMap<String, Vec<u8>>,
    }

    thread_local! {
        static HOST_STATE: RefCell<WebHostState> = RefCell::new(WebHostState::default());
    }

    pub(crate) fn with_state<R>(f: impl FnOnce(&mut WebHostState) -> R) -> R {
        HOST_STATE.with(|cell| f(&mut cell.borrow_mut()))
    }
}

use host_state::with_state;

/// Liga o log em memoria e o hook de panico. Opcional: as funcoes exportadas
/// ja o fazem.
#[wasm_bindgen]
pub fn init_web() {
    panic_guard::install();
}

/// Devolve os metadados basicos do app serializados em JSON (`camelCase`),
/// no mesmo contrato usado pelo host desktop.
#[wasm_bindgen]
pub fn app_info_json() -> Result<String, JsValue> {
    panic_guard::guard(app_info_json_inner)
}

/// Serializa a `View` solicitada em JSON `camelCase` identico ao desktop.
#[wasm_bindgen]
pub fn view_json(key_json: &str) -> Result<String, JsValue> {
    panic_guard::guard(|| view_json_inner(key_json))
}

/// A grade do Calendario para o `CalendarRequest` em JSON, identica ao desktop.
#[wasm_bindgen]
pub fn calendar_json(request_json: &str) -> Result<String, JsValue> {
    panic_guard::guard(|| calendar_json_inner(request_json))
}

/// A ficha (`PlayerDrawerView`) do atleta, identica ao desktop.
#[wasm_bindgen]
pub fn player_json(player_id: u32) -> Result<String, JsValue> {
    panic_guard::guard(|| player_json_inner(player_id))
}

/// Cria o jogo do pedido em JSON (`NewGameRequest`) sobre os bytes do `.uaipack`.
/// A sessao ativa so e trocada se a nova nascer inteira.
#[wasm_bindgen]
pub fn new_game_json(req_json: &str, pack_bytes: &[u8]) -> Result<(), JsValue> {
    panic_guard::guard(|| new_game_json_inner(req_json, pack_bytes))
}

/// Previa pura (`NewGamePreview` em JSON): reputacao da ficha e competicoes do pack.
#[wasm_bindgen]
pub fn preview_new_game_json(req_json: &str, pack_bytes: &[u8]) -> Result<String, JsValue> {
    panic_guard::guard(|| preview_new_game_json_inner(req_json, pack_bytes))
}

/// Valida e encaminha um comando do usuario em JSON (`UserCommandDto`).
#[wasm_bindgen]
pub fn send_command_json(cmd_json: &str) -> Result<(), JsValue> {
    panic_guard::guard(|| send_command_json_inner(cmd_json))
}

/// Roda um dia (`run_until`) e devolve o `AdvanceStepDto` em JSON. O Worker
/// chama uma vez por dia, o que da ao usuario o ponto de cancelamento.
#[wasm_bindgen]
pub fn advance_step_json() -> Result<String, JsValue> {
    panic_guard::guard(advance_step_json_inner)
}

/// Um passo da rodada ao vivo (`MatchStepUntilDto` em JSON); devolve o
/// `MatchStepOutcomeDto` em JSON.
#[wasm_bindgen]
pub fn match_step_json(until_json: &str) -> Result<String, JsValue> {
    panic_guard::guard(|| match_step_json_inner(until_json))
}

/// Zera o contador de autosave e devolve os bytes `.uaifoot` para o Worker gravar.
#[wasm_bindgen]
pub fn autosave_bytes() -> Result<Vec<u8>, JsValue> {
    panic_guard::guard(autosave_bytes_inner)
}

/// Lista os metadados de saves conhecidos pelo host web.
#[wasm_bindgen]
pub fn saves_list_json() -> Result<String, JsValue> {
    panic_guard::guard(saves_list_json_inner)
}

/// Carrega um save pelo identificador no host web.
#[wasm_bindgen]
pub fn saves_load(id: &str) -> Result<(), JsValue> {
    panic_guard::guard(|| saves_load_inner(id))
}

/// Exporta os bytes brutos `.uaifoot` de um save pelo identificador.
#[wasm_bindgen]
pub fn saves_export_bytes(id: &str) -> Result<Vec<u8>, JsValue> {
    panic_guard::guard(|| saves_export_bytes_inner(id))
}

/// Valida um buffer `.uaifoot` nao confiavel via `uaifoot-save` e devolve os
/// metadados estruturados em JSON `camelCase` (sem alterar a sessao ativa).
#[wasm_bindgen]
pub fn saves_validate_bytes_json(bytes: &[u8]) -> Result<String, JsValue> {
    panic_guard::guard(|| saves_validate_bytes_json_inner(bytes))
}

/// Valida e carrega um buffer `.uaifoot` como a sessao ativa do motor web,
/// devolvendo os metadados da sessao carregada em JSON `camelCase`.
#[wasm_bindgen]
pub fn saves_load_bytes_json(bytes: &[u8]) -> Result<String, JsValue> {
    panic_guard::guard(|| saves_load_bytes_json_inner(bytes))
}

/// Codifica a sessao ativa do motor web no formato binario `.uaifoot`.
#[wasm_bindgen]
pub fn saves_encode_current_bytes() -> Result<Vec<u8>, JsValue> {
    panic_guard::guard(saves_encode_current_bytes_inner)
}

/// Devolve o resumo da sessao ativa (data, clube, pack, versao e hash blake3)
/// em JSON `camelCase`, ou `"null"` se nao houver sessao ativa.
#[wasm_bindgen]
pub fn session_summary_json() -> Result<String, JsValue> {
    panic_guard::guard(session_summary_json_inner)
}

/// Devolve as configuracoes globais atuais em JSON `camelCase`.
#[wasm_bindgen]
pub fn settings_get_json() -> Result<String, JsValue> {
    panic_guard::guard(settings_get_json_inner)
}

/// Atualiza as configuracoes globais em JSON `camelCase`.
#[wasm_bindgen]
pub fn settings_set_json(next_json: &str) -> Result<(), JsValue> {
    panic_guard::guard(|| settings_set_json_inner(next_json))
}

/// Devolve as linhas atuais do buffer de logs `tracing` em JSON (`string[]`).
/// Funciona mesmo apos um panico anterior para permitir a geracao do relatorio de bug.
#[wasm_bindgen]
pub fn log_lines_json() -> Result<String, JsValue> {
    log_lines_json_inner().map_err(|e| JsValue::from(panic_guard::build_falha(&e)))
}

/// Devolve as entradas do log de replay da sessao ativa em JSON (ou `"[]"` sem sessao).
/// Funciona mesmo apos um panico anterior para permitir a geracao do relatorio de bug
/// sem mutar o `log_buffer`.
#[wasm_bindgen]
pub fn replay_log_json() -> Result<String, JsValue> {
    replay_log_json_inner().map_err(|e| JsValue::from(panic_guard::build_falha(&e)))
}

fn app_info_json_inner() -> Result<String, WebError> {
    with_state(|state| {
        serialize_app_info(state.session.as_ref(), HostPlatform::Web)
            .map_err(|e| WebError::Serializacao(e.to_string()))
    })
}

fn view_json_inner(key_json: &str) -> Result<String, WebError> {
    let key: ViewKey =
        serde_json::from_str(key_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    with_state(|state| {
        serialize_view(state.session.as_ref(), key)
            .map_err(|e| WebError::Serializacao(e.to_string()))
    })
}

fn calendar_json_inner(request_json: &str) -> Result<String, WebError> {
    let request: CalendarRequest =
        serde_json::from_str(request_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    with_state(|state| {
        serialize_calendar(state.session.as_ref(), request)
            .map_err(|e| WebError::Serializacao(e.to_string()))
    })
}

fn player_json_inner(player_id: u32) -> Result<String, WebError> {
    with_state(|state| {
        serialize_player(state.session.as_ref(), player_id)
            .map_err(|e| WebError::Serializacao(e.to_string()))
    })
}

fn new_game_json_inner(req_json: &str, pack_bytes: &[u8]) -> Result<(), WebError> {
    let req: NewGameRequest =
        serde_json::from_str(req_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    let session = new_game_from_request(pack_bytes, &req).map_err(WebError::Engine)?;
    with_state(|state| state.session = Some(session));
    Ok(())
}

fn preview_new_game_json_inner(req_json: &str, pack_bytes: &[u8]) -> Result<String, WebError> {
    let req: NewGameRequest =
        serde_json::from_str(req_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    let preview = preview_new_game(pack_bytes, &req).map_err(WebError::Engine)?;
    serde_json::to_string(&preview).map_err(|e| WebError::Serializacao(e.to_string()))
}

fn send_command_json_inner(cmd_json: &str) -> Result<(), WebError> {
    let cmd: UserCommandDto =
        serde_json::from_str(cmd_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    with_state(|state| {
        let Some(session) = state.session.as_mut() else {
            return Err(WebError::Estado("nenhuma sessao ativa no motor".to_owned()));
        };
        uaifoot_engine::dto::apply_user_command_dto(session, cmd).map_err(WebError::Engine)
    })
}

fn advance_step_json_inner() -> Result<String, WebError> {
    with_state(|state| {
        let Some(session) = state.session.as_mut() else {
            return Err(WebError::Estado("nenhuma sessao ativa no motor".to_owned()));
        };
        let step = uaifoot_engine::dto::advance_step(session).map_err(WebError::Engine)?;
        serde_json::to_string(&step).map_err(|e| WebError::Serializacao(e.to_string()))
    })
}

fn match_step_json_inner(until_json: &str) -> Result<String, WebError> {
    let until: MatchStepUntilDto =
        serde_json::from_str(until_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    with_state(|state| {
        let Some(session) = state.session.as_mut() else {
            return Err(WebError::Estado("nenhuma sessao ativa no motor".to_owned()));
        };
        let feito = uaifoot_engine::dto::match_step(session, until).map_err(WebError::Engine)?;
        serde_json::to_string(&feito).map_err(|e| WebError::Serializacao(e.to_string()))
    })
}

fn autosave_bytes_inner() -> Result<Vec<u8>, WebError> {
    with_state(|state| {
        let Some(session) = state.session.as_mut() else {
            return Err(WebError::Estado("nenhuma sessao ativa no motor".to_owned()));
        };
        let mut bytes = Vec::new();
        session
            .autosave(|b| {
                bytes = b.to_vec();
                Ok::<(), EngineError>(())
            })
            .map_err(WebError::Engine)?;
        Ok(bytes)
    })
}

fn log_lines_json_inner() -> Result<String, WebError> {
    serde_json::to_string(&log_buffer::lines()).map_err(|e| WebError::Serializacao(e.to_string()))
}

fn replay_log_json_inner() -> Result<String, WebError> {
    with_state(|state| match state.session.as_ref() {
        Some(session) => serde_json::to_string(session.replay_entries())
            .map_err(|e| WebError::Serializacao(e.to_string())),
        None => Ok("[]".to_owned()),
    })
}

fn saves_list_json_inner() -> Result<String, WebError> {
    let list: Vec<SaveSlotMeta> = Vec::new();
    serde_json::to_string(&list).map_err(|e| WebError::Serializacao(e.to_string()))
}

fn saves_load_inner(id: &str) -> Result<(), WebError> {
    with_state(|state| {
        if state.saves.contains_key(id) {
            Ok(())
        } else {
            Err(WebError::Estado(format!("save `{id}` nao encontrado")))
        }
    })
}

fn saves_export_bytes_inner(id: &str) -> Result<Vec<u8>, WebError> {
    with_state(|state| {
        state
            .saves
            .get(id)
            .cloned()
            .ok_or_else(|| WebError::Estado(format!("save `{id}` nao encontrado")))
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct StructuredSaveError {
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    found_version: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_version: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct WebSaveSummary {
    club_name: String,
    game_date: String,
    app_version: String,
    pack_id: String,
    format_version: u32,
    content_hash: String,
}

fn format_date(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

fn format_hash_hex(hash: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for byte in hash {
        use std::fmt::Write;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

fn extract_club_name(session: &GameSession) -> String {
    let state = session.sim_state();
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

fn extract_club_name_from_save(save: &SaveFile) -> String {
    let Some(coach_id) = save.state.world.tecnico_do_usuario() else {
        return String::new();
    };
    save.state
        .world
        .clubes
        .iter()
        .find(|(_, club)| club.tecnico == coach_id)
        .and_then(|(_, club)| save.state.world.nomes.get(club.nome).ok())
        .map(str::to_owned)
        .unwrap_or_default()
}

fn structured_error(
    code: &str,
    message: String,
    found_version: Option<u32>,
    expected_version: Option<u32>,
) -> WebError {
    let payload = StructuredSaveError {
        code: code.to_owned(),
        message: message.clone(),
        found_version,
        expected_version,
    };
    let raw = serde_json::to_string(&payload).unwrap_or(message);
    WebError::Estado(raw)
}

fn save_error_to_web_error(err: &SaveError) -> WebError {
    match err {
        SaveError::VersaoIncompativel {
            encontrada,
            esperada,
        } => structured_error(
            "incompatible_version",
            err.to_string(),
            Some(*encontrada),
            Some(*esperada),
        ),
        SaveError::MagicInvalido => structured_error("invalid_magic", err.to_string(), None, None),
        SaveError::HashDivergente => structured_error("hash_mismatch", err.to_string(), None, None),
        SaveError::Truncado => structured_error("truncated", err.to_string(), None, None),
        SaveError::LimiteExcedido { .. } | SaveError::SaveSizeBudgetExceeded { .. } => {
            structured_error("limit_exceeded", err.to_string(), None, None)
        }
        SaveError::Decodificacao(_) => structured_error("corrupted", err.to_string(), None, None),
        SaveError::VersaoFutura {
            encontrada,
            suportada,
        } => structured_error(
            "future_version",
            err.to_string(),
            Some(*encontrada),
            Some(*suportada),
        ),
        SaveError::MigracaoFalhou { .. } => {
            structured_error("migration_failed", err.to_string(), None, None)
        }
    }
}

fn engine_error_to_save_web_error(err: EngineError) -> WebError {
    match err {
        EngineError::Save(ref save_err) => save_error_to_web_error(save_err),
        other => WebError::Engine(other),
    }
}

fn check_save_byte_limit(bytes: &[u8]) -> Result<(), WebError> {
    let len = bytes.len() as u64;
    if len > MAX_SAVE_BYTES {
        return Err(save_error_to_web_error(&SaveError::LimiteExcedido {
            declarado: len,
            limite: MAX_SAVE_BYTES,
        }));
    }
    Ok(())
}

fn summary_from_save(save: &SaveFile) -> WebSaveSummary {
    WebSaveSummary {
        club_name: extract_club_name_from_save(save),
        game_date: format_date(save.state.world.data),
        app_version: save.header.app_version.clone(),
        pack_id: save.header.pack_id.clone(),
        format_version: save.header.format_version,
        content_hash: format_hash_hex(&save.header.content_hash),
    }
}

fn summary_from_session(session: &GameSession) -> Result<WebSaveSummary, WebError> {
    let hash = session
        .content_hash()
        .map_err(engine_error_to_save_web_error)?;
    let state = session.sim_state();
    Ok(WebSaveSummary {
        club_name: extract_club_name(session),
        game_date: format_date(state.world.data),
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        pack_id: state.opcoes_fixas.pack_id.clone(),
        format_version: FORMAT_VERSION,
        content_hash: format_hash_hex(&hash),
    })
}

fn saves_validate_bytes_json_inner(bytes: &[u8]) -> Result<String, WebError> {
    check_save_byte_limit(bytes)?;
    let save = decode_save(bytes).map_err(|e| save_error_to_web_error(&e))?;
    let summary = summary_from_save(&save);
    serde_json::to_string(&summary).map_err(|e| WebError::Serializacao(e.to_string()))
}

fn saves_load_bytes_json_inner(bytes: &[u8]) -> Result<String, WebError> {
    check_save_byte_limit(bytes)?;
    let session = load_session(bytes).map_err(engine_error_to_save_web_error)?;
    let summary = summary_from_session(&session)?;
    with_state(|state| {
        state.session = Some(session);
    });
    serde_json::to_string(&summary).map_err(|e| WebError::Serializacao(e.to_string()))
}

fn saves_encode_current_bytes_inner() -> Result<Vec<u8>, WebError> {
    with_state(|state| {
        let Some(session) = state.session.as_ref() else {
            return Err(structured_error(
                "not_found",
                "nenhuma sessao ativa para salvar".to_owned(),
                None,
                None,
            ));
        };
        session.save().map_err(engine_error_to_save_web_error)
    })
}

fn session_summary_json_inner() -> Result<String, WebError> {
    with_state(|state| {
        let Some(session) = state.session.as_ref() else {
            return Ok("null".to_owned());
        };
        let summary = summary_from_session(session)?;
        serde_json::to_string(&summary).map_err(|e| WebError::Serializacao(e.to_string()))
    })
}

fn settings_get_json_inner() -> Result<String, WebError> {
    with_state(|state| {
        serde_json::to_string(&state.settings).map_err(|e| WebError::Serializacao(e.to_string()))
    })
}

fn settings_set_json_inner(next_json: &str) -> Result<(), WebError> {
    let next: AppSettings =
        serde_json::from_str(next_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    with_state(|state| {
        state.settings = next;
    });
    Ok(())
}

/// Executa a sessao de referencia sobre um `.uaipack` e devolve o
/// `content_hash` final em hexadecimal. A excecao lancada e uma [`Falha`].
#[wasm_bindgen]
pub fn run_reference_session_hex(pack_bytes: &[u8]) -> Result<String, JsValue> {
    panic_guard::guard(|| {
        tracing::info!(bytes = pack_bytes.len(), "sessao de referencia");
        let hash = run_reference_session(pack_bytes, &ReferenceSessionSpec::epic7_live())?;
        Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
    })
}

#[cfg(test)]
mod host_tests {
    use super::*;

    #[test]
    fn view_json_matches_engine_serialization_byte_for_byte()
    -> Result<(), Box<dyn std::error::Error>> {
        for (key, key_json) in [
            (ViewKey::About, "\"about\""),
            (ViewKey::Home, "\"home\""),
            (ViewKey::Inbox, "\"inbox\""),
            (ViewKey::Calendar, "\"calendar\""),
            (ViewKey::Career, "\"career\""),
            (ViewKey::Offers, "\"offers\""),
            (ViewKey::Settings, "\"settings\""),
            (ViewKey::SeasonEnd, "\"seasonEnd\""),
            (ViewKey::Dismissal, "\"dismissal\""),
        ] {
            let web_raw = view_json_inner(key_json)?;
            let engine_raw = serialize_view(None, key)?;
            assert_eq!(web_raw, engine_raw);
        }
        Ok(())
    }

    #[test]
    fn settings_roundtrip_works_in_web_host() -> Result<(), Box<dyn std::error::Error>> {
        settings_set_json_inner(r#"{"theme":"light","fontScale":1.25}"#)?;
        let raw = settings_get_json_inner()?;
        let parsed: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(parsed["theme"], "light");
        assert_eq!(parsed["fontScale"], 1.25);
        settings_set_json_inner(r#"{"theme":"dark","fontScale":1.0}"#)?;
        Ok(())
    }

    #[test]
    fn domain_errors_map_to_estado_and_bad_json_maps_to_serializacao()
    -> Result<(), Box<dyn std::error::Error>> {
        let new_game_err = new_game_json_inner(
            r#"{"packId":"sample-2027","seed":"42","modo":"carreira"}"#,
            b"x",
        );
        assert!(matches!(new_game_err, Err(WebError::Engine(_))));
        assert!(matches!(
            new_game_json_inner("{invalido", b""),
            Err(WebError::Serializacao(_))
        ));

        let cmd_err = send_command_json_inner(r#"{"type":"avancarDia"}"#);
        assert!(matches!(cmd_err, Err(WebError::Estado(_))));
        assert!(matches!(
            send_command_json_inner(r#"{"type":"desconhecido"}"#),
            Err(WebError::Serializacao(_))
        ));

        assert_eq!(saves_list_json_inner()?, "[]");
        assert!(matches!(
            saves_load_inner("slot-1"),
            Err(WebError::Estado(msg)) if msg.contains("slot-1")
        ));
        assert!(matches!(
            saves_export_bytes_inner("slot-1"),
            Err(WebError::Estado(msg)) if msg.contains("slot-1")
        ));
        Ok(())
    }

    #[test]
    fn saves_validate_rejects_untrusted_bytes_with_structured_errors()
    -> Result<(), Box<dyn std::error::Error>> {
        let bad_magic = saves_validate_bytes_json_inner(b"NOT_A_UAIFOOT_FILE");
        let Err(WebError::Estado(raw)) = bad_magic else {
            return Err("esperava erro estruturado para magic invalido".into());
        };
        let parsed: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(parsed["code"], "invalid_magic");

        let truncated = saves_validate_bytes_json_inner(b"UAIFOOT\0");
        let Err(WebError::Estado(raw_trunc)) = truncated else {
            return Err("esperava erro estruturado para save truncado".into());
        };
        let parsed_trunc: serde_json::Value = serde_json::from_str(&raw_trunc)?;
        assert_eq!(parsed_trunc["code"], "truncated");

        Ok(())
    }

    fn load_mini_pack_bytes() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        fn collect(
            dir: &std::path::Path,
            prefix: &str,
            files: &mut uaifoot_engine::PackFiles,
        ) -> std::io::Result<()> {
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
                if entry.file_type()?.is_dir() {
                    collect(&entry.path(), &format!("{name}/"), files)?;
                } else {
                    files.insert(name, std::fs::read(entry.path())?);
                }
            }
            Ok(())
        }
        let mut files = uaifoot_engine::PackFiles::new();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mini");
        collect(&dir, "", &mut files)?;
        let (pack, _) = uaifoot_engine::build_pack(&files)?;
        Ok(pack)
    }

    struct SessionResetGuard;

    impl Drop for SessionResetGuard {
        fn drop(&mut self) {
            with_state(|state| {
                state.session = None;
            });
        }
    }

    #[test]
    fn definir_opcao_reflete_na_view_e_chave_fixa_e_recusada()
    -> Result<(), Box<dyn std::error::Error>> {
        let _reset = SessionResetGuard;
        new_game_json_inner(
            r#"{"packId":"mini","seed":"42","modo":"livre"}"#,
            &load_mini_pack_bytes()?,
        )?;
        send_command_json_inner(r#"{"type":"definirOpcao","data":{"chave":"caos","valor":"80"}}"#)?;
        let view: serde_json::Value = serde_json::from_str(&view_json_inner("\"settings\"")?)?;
        assert_eq!(view["adjustable"]["caos"], 80);
        assert!(matches!(
            send_command_json_inner(
                r#"{"type":"definirOpcao","data":{"chave":"seed","valor":"1"}}"#
            ),
            Err(WebError::Engine(_))
        ));
        Ok(())
    }

    #[test]
    fn saves_load_and_encode_roundtrip_preserves_date_and_blake3_hash()
    -> Result<(), Box<dyn std::error::Error>> {
        let _reset = SessionResetGuard;
        let pack = load_mini_pack_bytes()?;
        let mut session = uaifoot_engine::new_game(
            &pack,
            42,
            uaifoot_engine::FixedSaveOptions {
                pack_id: String::new(),
                seed: 0,
                modo: uaifoot_engine::ModoJogo::Carreira,
                selecao_alvo: None,
            },
        )?;
        let _ = session.advance()?;
        let original_bytes = session.save()?;

        let validated_raw = saves_validate_bytes_json_inner(&original_bytes)?;
        let validated: serde_json::Value = serde_json::from_str(&validated_raw)?;
        assert_eq!(validated["formatVersion"], FORMAT_VERSION);
        let original_date = validated["gameDate"]
            .as_str()
            .ok_or("gameDate ausente")?
            .to_owned();
        let original_hash = validated["contentHash"]
            .as_str()
            .ok_or("contentHash ausente")?
            .to_owned();
        assert_eq!(original_hash.len(), 64);

        let loaded_raw = saves_load_bytes_json_inner(&original_bytes)?;
        let loaded: serde_json::Value = serde_json::from_str(&loaded_raw)?;
        assert_eq!(loaded["gameDate"], original_date);
        assert_eq!(loaded["contentHash"], original_hash);

        let exported_bytes = saves_encode_current_bytes_inner()?;
        let revalidated_raw = saves_validate_bytes_json_inner(&exported_bytes)?;
        let revalidated: serde_json::Value = serde_json::from_str(&revalidated_raw)?;
        assert_eq!(revalidated["gameDate"], original_date);
        assert_eq!(revalidated["contentHash"], original_hash);

        let summary_raw = session_summary_json_inner()?;
        let summary: serde_json::Value = serde_json::from_str(&summary_raw)?;
        assert_eq!(summary["gameDate"], original_date);
        assert_eq!(summary["contentHash"], original_hash);

        // Testa versao incompativel (primeiros 8 bytes = magic, byte 8 = format_version varint < 128)
        let mut bad_version = original_bytes.clone();
        bad_version[8] = 99;
        let Err(WebError::Estado(raw_ver)) = saves_validate_bytes_json_inner(&bad_version) else {
            return Err("esperava erro estruturado para versao incompativel".into());
        };
        let parsed_ver: serde_json::Value = serde_json::from_str(&raw_ver)?;
        assert_eq!(parsed_ver["code"], "incompatible_version");
        assert_eq!(parsed_ver["foundVersion"], 99);
        assert_eq!(parsed_ver["expectedVersion"], FORMAT_VERSION);

        // Testa hash_mismatch (adultera um byte do content_hash no cabecalho) mantendo sessao ativa
        let decoded = decode_save(&original_bytes)?;
        let mut tampered_save = decoded;
        tampered_save.header.content_hash[0] ^= 0xff;
        let tampered_bytes = uaifoot_engine::encode_save(&tampered_save)?;
        let Err(WebError::Estado(raw_hash)) = saves_load_bytes_json_inner(&tampered_bytes) else {
            return Err("esperava erro estruturado para hash_mismatch".into());
        };
        let parsed_hash: serde_json::Value = serde_json::from_str(&raw_hash)?;
        assert_eq!(parsed_hash["code"], "hash_mismatch");

        // Sessao ativa anterior deve permanecer intacta apos tentativa de carga adulterada
        let after_tamper_raw = session_summary_json_inner()?;
        let after_tamper: serde_json::Value = serde_json::from_str(&after_tamper_raw)?;
        assert_eq!(after_tamper["contentHash"], original_hash);

        // Testa corrupted (magic e format_version validos, mas UTF-8 invalido em app_version do cabecalho)
        let mut corrupted_header = original_bytes.clone();
        corrupted_header[10] = 0xff;
        corrupted_header[11] = 0xff;
        let Err(WebError::Estado(raw_corrupt)) = saves_validate_bytes_json_inner(&corrupted_header)
        else {
            return Err("esperava erro estruturado para cabecalho corrompido".into());
        };
        let parsed_corrupt: serde_json::Value = serde_json::from_str(&raw_corrupt)?;
        assert_eq!(parsed_corrupt["code"], "corrupted");

        // Testa mapeamento de limit_exceeded (sem alocar 256 MiB)
        let WebError::Estado(raw_limit) = save_error_to_web_error(&SaveError::LimiteExcedido {
            declarado: MAX_SAVE_BYTES + 1,
            limite: MAX_SAVE_BYTES,
        }) else {
            return Err("esperava erro estruturado para limit_exceeded".into());
        };
        let parsed_limit: serde_json::Value = serde_json::from_str(&raw_limit)?;
        assert_eq!(parsed_limit["code"], "limit_exceeded");

        Ok(())
    }

    #[test]
    fn match_step_runs_on_the_open_match_day() -> Result<(), Box<dyn std::error::Error>> {
        let _reset = SessionResetGuard;
        new_game_json_inner(
            r#"{"packId":"mini","seed":"42","modo":"livre"}"#,
            &load_mini_pack_bytes()?,
        )?;
        send_command_json_inner(r#"{"type":"escolherClube","data":{"clubId":0}}"#)?;
        for _ in 0..366 {
            let step: serde_json::Value = serde_json::from_str(&advance_step_json_inner()?)?;
            assert_ne!(step["stop"], "blocked");
            if step["stop"] == "preMatch" {
                send_command_json_inner(r#"{"type":"iniciarPartida"}"#)?;
                let fim = match_step_json_inner(r#"{"type":"end"}"#)?;
                assert!(fim.starts_with(r#"{"type":"dayClosed""#), "{fim}");
                return Ok(());
            }
        }
        Err("sem jogo do usuario em um ano".into())
    }

    #[test]
    fn advance_step_and_autosave_bytes_run_on_the_active_session()
    -> Result<(), Box<dyn std::error::Error>> {
        let _reset = SessionResetGuard;
        with_state(|state| {
            state.session = None;
        });
        assert!(matches!(
            advance_step_json_inner(),
            Err(WebError::Estado(_))
        ));
        assert!(matches!(autosave_bytes_inner(), Err(WebError::Estado(_))));

        new_game_json_inner(
            r#"{"packId":"mini","seed":"42","modo":"livre"}"#,
            &load_mini_pack_bytes()?,
        )?;
        let before: serde_json::Value = serde_json::from_str(&session_summary_json_inner()?)?;
        let step: serde_json::Value = serde_json::from_str(&advance_step_json_inner()?)?;
        assert_ne!(step["date"], before["gameDate"]);
        assert!(step["autosaveDue"].is_boolean());

        // o resumo lido depois do autosave descreve exatamente os bytes entregues
        let bytes = autosave_bytes_inner()?;
        let saved: serde_json::Value =
            serde_json::from_str(&saves_validate_bytes_json_inner(&bytes)?)?;
        let after: serde_json::Value = serde_json::from_str(&session_summary_json_inner()?)?;
        assert_eq!(saved["contentHash"], after["contentHash"]);
        assert_eq!(saved["gameDate"], step["date"]);
        assert_eq!(replay_log_json_inner()?, "[]");
        Ok(())
    }

    #[test]
    fn calendar_json_passes_the_request_to_the_engine() -> Result<(), Box<dyn std::error::Error>> {
        let _reset = SessionResetGuard;
        new_game_json_inner(
            r#"{"packId":"mini","seed":"42","modo":"livre"}"#,
            &load_mini_pack_bytes()?,
        )?;
        let request = CalendarRequest {
            year: Some(2027),
            month: Some(3),
            scope: uaifoot_engine::CalendarScope::AllCompetitions,
        };
        let esperado = with_state(|state| serialize_calendar(state.session.as_ref(), request))?;
        let raw = calendar_json_inner(r#"{"year":2027,"month":3,"scope":"allCompetitions"}"#)?;
        assert_eq!(raw, esperado);
        assert_ne!(
            raw,
            calendar_json_inner(r#"{"year":null,"month":null,"scope":"myClub"}"#)?
        );
        Ok(())
    }

    #[test]
    fn log_lines_and_replay_log_serialize_as_json() -> Result<(), Box<dyn std::error::Error>> {
        let _reset = SessionResetGuard;
        panic_guard::reset_panic_state();

        log_buffer::push("INFO linha-diagnostico".to_owned());
        let logs_raw = log_lines_json_inner()?;
        let logs: Vec<String> = serde_json::from_str(&logs_raw)?;
        assert!(logs.iter().any(|l| l.contains("linha-diagnostico")));

        with_state(|state| {
            state.session = None;
        });
        assert_eq!(replay_log_json_inner()?, "[]");

        // Sessao ativa com entrada mutante no log de replay
        new_game_json_inner(
            r#"{"packId":"mini","seed":"42","modo":"livre"}"#,
            &load_mini_pack_bytes()?,
        )?;
        send_command_json_inner(r#"{"type":"definirOpcao","data":{"chave":"caos","valor":"75"}}"#)?;
        let replay_raw = replay_log_json_inner()?;
        let replay_entries: Vec<serde_json::Value> = serde_json::from_str(&replay_raw)?;
        assert!(!replay_entries.is_empty());

        // Apos panico, leituras de diagnostico continuam funcionando sem adicionar erro espurio
        panic_guard::mark_panicked();
        let before_count = log_buffer::lines().len();
        let post_panic_logs: Vec<String> = serde_json::from_str(&log_lines_json_inner()?)?;
        let post_panic_replay: Vec<serde_json::Value> =
            serde_json::from_str(&replay_log_json_inner()?)?;
        let after_lines = log_buffer::lines();

        assert!(
            post_panic_logs
                .iter()
                .any(|l| l.contains("linha-diagnostico"))
        );
        assert_eq!(post_panic_replay.len(), replay_entries.len());
        assert_eq!(after_lines.len(), before_count);

        panic_guard::reset_panic_state();
        Ok(())
    }
}

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use wasm_bindgen_test::{console_log, wasm_bindgen_test, wasm_bindgen_test_configure};

    use super::*;

    // o mesmo ambiente de producao: um Web Worker
    wasm_bindgen_test_configure!(run_in_dedicated_worker);

    /// Gerado por `uaifoot pack build data/mini`.
    const PACK: &[u8] = include_bytes!(env!("UAIFOOT_SAMPLE_PACK"));

    #[wasm_bindgen(inline_js = "
        export function campo(o, nome) { return String(o[nome]) }
        export function agente() { return navigator.userAgent }
    ")]
    extern "C" {
        fn campo(o: &JsValue, nome: &str) -> String;
        fn agente() -> String;
    }

    #[wasm_bindgen_test]
    fn reference_session_hash() -> Result<(), JsValue> {
        init_web();
        let hash = run_reference_session_hex(PACK)?;
        assert!(
            log_buffer::lines()
                .iter()
                .any(|l| l.contains("sessao de referencia"))
        );
        assert_eq!(hash.len(), 64);
        assert_eq!(run_reference_session_hex(PACK)?, hash);
        // lido pelo job de comparacao do CI
        console_log!("reference-hash wasm {hash}");
        console_log!("user-agent {}", agente());
        Ok(())
    }

    #[wasm_bindgen_test]
    fn corrupt_pack_is_a_structured_error() -> Result<(), JsValue> {
        let erro = run_reference_session_hex(b"lixo")
            .err()
            .ok_or("aceitou um pack corrompido")?;
        assert_eq!(campo(&erro, "tipo"), "engine");
        assert!(!campo(&erro, "mensagem").is_empty());
        assert!(campo(&erro, "logs").contains("ERROR"));
        Ok(())
    }
}
