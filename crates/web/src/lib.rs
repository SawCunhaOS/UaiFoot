//! Host web (wasm): ponte single-thread sobre o motor.

pub mod log_buffer;
pub mod panic_guard;

use uaifoot_engine::dto::{
    AppSettings, HostPlatform, NewGameRequest, SaveSlotMeta, UserCommandDto, ViewKey,
    serialize_app_info, serialize_view,
};
use uaifoot_engine::{ReferenceSessionSpec, run_reference_session};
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

/// Valida o pedido de novo jogo em JSON (`NewGameRequest`).
#[wasm_bindgen]
pub fn new_game_json(req_json: &str) -> Result<(), JsValue> {
    panic_guard::guard(|| new_game_json_inner(req_json))
}

/// Valida e encaminha um comando do usuario em JSON (`UserCommandDto`).
#[wasm_bindgen]
pub fn send_command_json(cmd_json: &str) -> Result<(), JsValue> {
    panic_guard::guard(|| send_command_json_inner(cmd_json))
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

fn new_game_json_inner(req_json: &str) -> Result<(), WebError> {
    let _req: NewGameRequest =
        serde_json::from_str(req_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    Err(WebError::Estado(
        "operacao `new_game` requer um pack carregado (disponivel a partir da Story 6.6)"
            .to_owned(),
    ))
}

fn send_command_json_inner(cmd_json: &str) -> Result<(), WebError> {
    let _cmd: UserCommandDto =
        serde_json::from_str(cmd_json).map_err(|e| WebError::Serializacao(e.to_string()))?;
    with_state(|state| {
        if state.session.is_none() {
            Err(WebError::Estado("nenhuma sessao ativa no motor".to_owned()))
        } else {
            Ok(())
        }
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
        let hash = run_reference_session(pack_bytes, &ReferenceSessionSpec::epic2_default())?;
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
        let new_game_err =
            new_game_json_inner(r#"{"packId":"sample-2027","seed":"42","modo":"carreira"}"#);
        assert!(matches!(new_game_err, Err(WebError::Estado(_))));
        assert!(matches!(
            new_game_json_inner("{invalido"),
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
